// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-parser.cc, src/json/json-parser.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::fast::scope::New;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just_move};
use crate::lib::algorithm::{copy_n_ptr, copy_n_str, find, find_if_2};
use crate::lib::array::{ArrayObjectDirectHandle2, array};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseScriptDetails, OptionalStorageBaseScriptDetails, optional, optional_2};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::system_error::errc_;
use crate::lib::tuple::{TupleObjectHandleRef, TupleObjectMaybeHandleRef, tie};
use crate::lib::utility::{PairObjectHandleFixedArray, PairObjectHandleObject, PairObjectHandleObjectTwoHashTable};
use crate::lib::vector::vector;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_2, BIT_FIELD_SHIFT_2, BitFieldBool3U8, BitFieldBool4U8, BitFieldEscapeKind,
    BitFieldJsonContinuationType, BitFieldUsize30,
};
use crate::src::base::bounds::is_in_range_u32_i32;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::base::small_vector::{SmallVector, SmallVectorObjectHandleAllocator128, SmallVectorObjectHandleAllocator16};
use crate::src::base::strings::hex_value;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, vector_of_array_ref, vector_of_with_size};
use crate::src::codegen::compiler::set_script_fields_from_details;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    AllocationHint, AllocationType, LanguageMode, MinimumCapacity, NewJSObjectType, ScriptEventType, ShouldThrow,
    TAGGED_SIZE,
};
use crate::src::common::high_allocation_throughput_scope::HighAllocationThroughputScope;
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::algorithm::{copy_n_str_usize, copy_n_u16};
use crate::src::debug::debug::Debug;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{DebuggableStackFrameIterator, FrameSummary, JavaScriptFrameSummary};
use crate::src::execution::isolate::{Isolate, StackLimitCheck, maybe_return, stack_check};
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleUndefinedString, Handle, HandleScope, New_2, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::{ArrayStorageAllocationMode, Factory, InternalizeString};
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::init::v8::V8;
use crate::src::numbers::conversions::double_to_smi_integer;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::descriptor_array::{DescriptorArray, FastIterableState};
use crate::src::objects::dictionary::{NumberDictionary, NumberDictionaryShape};
use crate::src::objects::elements_kind::{ElementsKind, is_fast_elements_kind};
use crate::src::objects::field_index::{FieldIndex, FieldIndexEncoding};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{
    HashTable, HashTableBase, ObjectMultiHashTableBase, ObjectMultiHashTableShape, ObjectTwoHashTable,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_heap_number_heap_object, is_js_function, is_js_object, is_js_receiver, is_script,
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
use crate::src::objects::oddball::{False, Null, True};
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined_object};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE, PropertyLocation};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    EqualityType, ExternalOneByteString, ExternalTwoByteString, GetChars, InternalizedString, SeqOneByteString,
    SeqSubStringKeyVtable, SeqTwoByteString, SequentialStringKeyVtable, SlicedString, String, StringShape, ThinString,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::union::{Union, UnionHeapNumberBigInt};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck_ge;
use crate::src::strings::char_predicates::{ascii_alpha_to_lower, is_decimal_digit};
use crate::src::strings::unicode::{Latin1, Utf16};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::memcopy::CopyChars;
use crate::src::utils::utils::{
    CompareCharsEqual, CompareCharsEqualUnsigned, compare_chars_equal, compare_chars_equal_i8,
    compare_chars_equal_i8_2, print_f, try_add_array_index_char_u16, try_add_array_index_char_u32,
    try_add_array_index_char_u8,
};
use crate::third_party::fast_float::src::include::fast_float::ascii_number::{
    is_made_of_four_digits_fast, parse_four_digits_unrolled, read4_to_u32,
};
use crate::third_party::fast_float::src::include::fast_float::float_common::{chars_format_, parse_options_t};
use crate::third_party::fast_float::src::include::fast_float::parse_number::from_chars_advanced_first;
use crate::third_party::highway::src::hwy::ops::generic_ops::{eq, gt, lt};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    all_false, find_known_first_true, load_u, or_mask128, set_u16, set_u8,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonString {
    pub start: u32,
    pub length: u32,
    pub bits: u8,
}

impl JsonString {
    #[inline(always)]
    pub unsafe fn index_value(&self) -> *mut u32 { &raw const self.start as *mut u32 }

    #[inline(always)]
    pub unsafe fn needs_conversion_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_needs_conversion(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn internalize_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_internalize(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_escape_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_escape(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn is_index_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_index(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 3, 1, value as u8) }
}

impl JsonString {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: 0, length: 0, bits: 0 } }

    #[inline]
    pub unsafe fn with_index(index: u32) -> Self {
        let mut this = Self { start: 0, length: 0, bits: 0 };
        *this.index_value() = index;
        this.set_is_index(true);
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
        let mut this = Self { start, length, bits: 0 };
        this.set_needs_conversion(needs_conversion);
        this.set_internalize(internalize);
        this.set_has_escape(has_escape);
        this
    }

    #[inline]
    pub unsafe fn internalize(self) -> bool { self.internalize_bit() }

    #[inline]
    pub unsafe fn needs_conversion(self) -> bool { self.needs_conversion_bit() }

    #[inline]
    pub unsafe fn has_escape(self) -> bool { self.has_escape_bit() }

    #[inline]
    pub unsafe fn start(self) -> u32 { self.start }

    #[inline]
    pub unsafe fn length(self) -> u32 { self.length }

    #[inline]
    pub unsafe fn index(mut self) -> u32 { *self.index_value() }

    #[inline]
    pub unsafe fn is_index(self) -> bool { self.is_index_bit() }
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
        let this = Self { string: JsonString::new(), value: Handle::<Object>::new() };
        unreachable!()
    }

    #[inline]
    pub unsafe fn with_string(string: JsonString) -> Self { Self { string, value: Handle::<Object>::new() } }

    #[inline]
    pub unsafe fn with_string_and_value(string: JsonString, value: Handle<Object>) -> Self { Self { string, value } }
}

impl New for JsonProperty {
    #[inline(always)]
    unsafe fn new() -> Self { JsonProperty::new() }
}

impl New_2<JsonString> for JsonProperty {
    #[inline(always)]
    unsafe fn new(string: JsonString) -> Self { JsonProperty::with_string(string) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParseInternalizer {
    pub isolate: *mut Isolate,
    pub reviver: Handle<JSReceiver>,
    pub source: Handle<String>,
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
    pub unsafe fn new(isolate: *mut Isolate, reviver: Handle<JSReceiver>, source: Handle<String>) -> Self {
        Self { isolate, reviver, source }
    }
}

impl ReviverMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn reviver_mode(number: u32) -> Self {
        if !matches!(number, 0..=2) {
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
    pub cursor_ref: *mut *const Char,
    pub cursor: *const Char,
}

/// Flushes the local cursor to `JsonParser::cursor` on construction and
/// reloads it on destruction for calls that access `JsonParser::cursor` or
/// may trigger GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendScope<Char> {
    pub cursor: *mut LocalCursor<Char>,
}

impl<Char: Copy> SuspendScope<Char> {
    #[inline(always)]
    pub unsafe fn new(cursor: *mut LocalCursor<Char>) -> Self {
        let this = Self { cursor };
        LocalCursor::<Char>::flush(this.cursor);
        this
    }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) { LocalCursor::<Char>::reload((*this).cursor); }
}

impl<Char: Copy> rt::Destroy for SuspendScope<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuspendScope<Char>) { SuspendScope::<Char>::destroy(this) }
}

impl<Char: Copy> LocalCursor<Char> {
    #[inline(always)]
    pub unsafe fn new(cursor: *mut *const Char) -> Self { Self { cursor_ref: cursor, cursor: *cursor } }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).cursor_ref.is_null() {
            *(*this).cursor_ref = (*this).cursor;
        }
    }

    #[inline(always)]
    pub unsafe fn flush(this: *mut Self) { *(*this).cursor_ref = (*this).cursor; }

    #[inline(always)]
    pub unsafe fn reload(this: *mut Self) { (*this).cursor = *(*this).cursor_ref; }

    #[inline(always)]
    pub unsafe fn release(this: *mut Self) {
        Self::flush(this);
        (*this).cursor_ref = std::ptr::null_mut::<*const Char>();
    }

    #[inline(always)]
    pub unsafe fn suspend(ret: *mut SuspendScope<Char>, this: *mut Self) { *ret = SuspendScope::<Char>::new(this); }

    #[inline(always)]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).cursor = (*this).cursor.add(1);
        this
    }

    #[inline(always)]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> *const Char {
        let v = (*this).cursor;
        (*this).cursor = v.add(1);
        v
    }

    #[inline(always)]
    pub unsafe fn add_assign(this: *mut Self, n: isize) -> *mut Self {
        (*this).cursor = (*this).cursor.offset(n);
        this
    }

    #[inline(always)]
    pub unsafe fn deref(this: *const Self) -> Char { *(*this).cursor }
}

impl LocalCursor<u8> {
    #[inline(always)]
    pub unsafe fn to_str_ref(this: *mut Self) -> *mut *const u8 { &raw mut (*this).cursor }
}

impl LocalCursor<u16> {
    #[inline(always)]
    pub unsafe fn to_u16_ptr_ref(this: *mut Self) -> *mut *const u16 { &raw mut (*this).cursor }
}

impl<Char: Copy> rt::Destroy for LocalCursor<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalCursor<Char>) { LocalCursor::<Char>::destroy(this) }
}

/// A json parser.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser<Char> {
    pub isolate: *mut Isolate,
    pub next: JsonToken,
    /// Indicates whether the bytes underneath source can relocate during GC.
    pub chars_may_relocate: bool,
    pub object_constructor: Handle<JSFunction>,
    pub original_source: Handle<String>,
    pub source: Handle<String>,
    /// Script details for error reporting. When provided, error Script
    /// objects will use this information instead of inferring from the
    /// stack frame.
    pub script_details: optional_2<ScriptDetails, OptionalMoveBaseScriptDetails>,
    /// The parsed value's source to be passed to the reviver, if the reviver is
    /// callable.
    pub parsed_val_node: MaybeHandle<Object>,
    /// Inline capacities sized to avoid heap reallocations on medium-sized JSON
    /// arrays and objects (~100 elements) while keeping the stack-allocated
    /// JsonParser modest (~2.5 KiB of inline buffers; JsonParser is not
    /// instantiated recursively).
    pub element_stack: SmallVectorObjectHandleAllocator128,
    pub property_stack: SmallVector<JsonProperty, 32>,
    pub double_elements: SmallVector<f64, 64>,
    pub smi_elements: SmallVector<i32, 64>,
    /// Cached pointer to the raw chars in source. In case source is on-heap, we
    /// register an update_pointers callback. For this reason, chars, cursor and
    /// end should never be locally cached across a possible allocation. The scope
    /// in which we cache chars has to be guarded by a DisallowGarbageCollection
    /// scope.
    pub cursor: *const Char,
    pub end: *const Char,
    pub chars: *const Char,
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
    /// True if ParseFastJsonObjectProperties matched all property keys against
    /// the feedback map in exact sequence with no trailing properties. Used by
    /// build_json_object for direct layout allocation.
    pub fast_keys_matched: bool,
    pub type_and_index: u32,
    pub _of: std::marker::PhantomData<Char>,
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
    pub const fn type_u8(number: u8) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }

    #[inline(always)]
    pub const fn type_u16(number: u8) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl<Char: Copy> JsonContinuation<Char> {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, type_: JsonContinuationType, index: usize) -> Self {
        Self {
            scope: HandleScope::new(isolate),
            max_index: 0,
            elements: 0,
            fast_keys_matched: false,
            type_and_index: BitFieldJsonContinuationType::encode_json_continuation_type(type_)
                | BitFieldUsize30::encode_usize::<{ BitFieldUsize30::MAX }, { BIT_FIELD_SHIFT_2 }>(index),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn set_type<const N: u32>(this: *mut Self, type_: JsonContinuationType) {
        (*this).type_and_index = BitFieldJsonContinuationType::update::<N, 0, 0>((*this).type_and_index, type_);
    }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        BitFieldUsize30::decode_u32_4::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>((*this).type_and_index)
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            scope: HandleScope::new_move(&raw mut (*p1).scope),
            max_index: (*p1).max_index,
            elements: (*p1).elements,
            fast_keys_matched: (*p1).fast_keys_matched,
            type_and_index: (*p1).type_and_index,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        HandleScope::assign_move(&raw mut (*this).scope, &raw mut (*p1).scope);
        (*this).max_index = (*p1).max_index;
        (*this).elements = (*p1).elements;
        (*this).fast_keys_matched = (*p1).fast_keys_matched;
        (*this).type_and_index = (*p1).type_and_index;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandleScope::destroy(&raw mut (*this).scope); }
}

impl JsonContinuation<u8> {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> JsonContinuationType {
        BitFieldJsonContinuationType::decode_json_continuation_type((*this).type_and_index)
    }
}

impl JsonContinuation<u16> {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> JsonContinuationType {
        BitFieldJsonContinuationType::decode_json_continuation_type_2((*this).type_and_index)
    }
}

impl<Char: Copy> rt::Destroy for JsonContinuation<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonContinuation<Char>) { JsonContinuation::<Char>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonContinuations<Char> {
    pub isolate: *mut Isolate,
    pub stack: vector<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>,
    pub cont: JsonContinuation<Char>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> JsonContinuations<Char> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate)
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
    {
        (*this).isolate = isolate;
        (*this).stack = vector::<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>::new();
        (*this).cont = JsonContinuation::<Char>::new(isolate, JsonContinuationType::Return, 0);
        vector::<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>::reserve_5(&raw mut (*this).stack, 16);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        while !vector::<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>::empty(&raw const (*this).stack) {
            Self::pop(this);
        }
        JsonContinuation::<Char>::destroy(&raw mut (*this).cont);
        vector::<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>::destroy_2(&raw mut (*this).stack);
    }

    #[inline]
    pub unsafe fn make(this: *mut Self, type_: JsonContinuationType, index: usize)
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
    {
        vector::<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>::emplace_back_move_2(
            &raw mut (*this).stack,
            &raw mut (*this).cont,
        );
        JsonContinuation::<Char>::assign_move(
            &raw mut (*this).cont,
            &mut rt::scoped(JsonContinuation::<Char>::new((*this).isolate, type_, index)).0,
        );
    }

    #[inline]
    pub unsafe fn close_and_escape(this: *mut Self, value: Handle<Object>) -> Handle<Object> {
        HandleScope::close_and_escape_object_handle(&raw mut (*this).cont.scope, value)
    }

    #[inline]
    pub unsafe fn close_and_escape_with_val_node(
        this: *mut Self,
        value: Handle<Object>,
        val_node: Handle<Object>,
    ) -> PairObjectHandleObject {
        let raw_val_node = val_node.deref_object();
        let escaped_value = HandleScope::close_and_escape_object_handle(&raw mut (*this).cont.scope, value);
        let escaped_val_node = HandleScope::close_and_escape_object_handle(
            &raw mut (*this).cont.scope,
            handle::<TaggedObject, Object>(raw_val_node, (*this).isolate),
        );
        PairObjectHandleObject::with_u1(escaped_value, escaped_val_node)
    }

    /// Pops the current continuation (closing its HandleScope) and recreates the
    /// handle(s) in the restored parent HandleScope. Using close_and_escape
    /// followed by Pop would redundantly close the current HandleScope twice (or
    /// three times when escaping two handles).
    #[inline]
    pub unsafe fn pop_and_escape(this: *mut Self, value: Handle<Object>) -> Handle<Object> {
        let raw_value = value.deref_object();
        Self::pop(this);
        handle::<TaggedObject, Object>(raw_value, (*this).isolate)
    }

    #[inline]
    pub unsafe fn pop_and_escape_with_val_node(
        this: *mut Self,
        value: Handle<Object>,
        val_node: DirectHandle<FixedArray>,
    ) -> PairObjectHandleFixedArray {
        let raw_value = value.deref_object();
        let raw_val_node = val_node.deref();
        Self::pop(this);
        PairObjectHandleFixedArray::with_u1(
            handle::<TaggedObject, Object>(raw_value, (*this).isolate),
            handle::<Tagged<FixedArray>, FixedArray>(raw_val_node, (*this).isolate),
        )
    }

    #[inline]
    pub unsafe fn pop_and_escape_with_val_node_object_two_hash_table(
        this: *mut Self,
        value: Handle<Object>,
        val_node: Handle<ObjectTwoHashTable>,
    ) -> PairObjectHandleObjectTwoHashTable {
        let raw_value = value.deref_object();
        let raw_val_node = val_node.deref();
        Self::pop(this);
        PairObjectHandleObjectTwoHashTable::with_u1(
            handle::<TaggedObject, Object>(raw_value, (*this).isolate),
            handle::<Tagged<ObjectTwoHashTable>, ObjectTwoHashTable>(raw_val_node, (*this).isolate),
        )
    }

    #[inline]
    pub unsafe fn current(this: *mut Self) -> *mut JsonContinuation<Char> { &raw mut (*this).cont }

    #[inline]
    pub unsafe fn current_const(this: *const Self) -> *const JsonContinuation<Char> { &raw const (*this).cont }

    #[inline]
    pub unsafe fn has_array_feedback(this: *const Self, element_stack_size: usize) -> bool
    where
        JsonContinuation<Char>: Type,
    {
        !vector::<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>::empty(&raw const (*this).stack)
            && matches!(
                <JsonContinuation<Char> as Type>::type_(vector::<
                    JsonContinuation<Char>,
                    allocator<JsonContinuation<Char>>,
                >::back_const(&raw const (*this).stack)),
                JsonContinuationType::ArrayElement
            )
            && JsonContinuation::<Char>::index(
                vector::<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>::back_const(
                    &raw const (*this).stack,
                ),
            ) < element_stack_size
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        JsonContinuation::<Char>::assign_move(
            &raw mut (*this).cont,
            vector::<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>::back(&raw mut (*this).stack),
        );
        vector::<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>::pop_back_2(&raw mut (*this).stack);
    }
}

impl<Char: Copy> rt::Destroy for JsonContinuations<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonContinuations<Char>) { JsonContinuations::<Char>::destroy(this) }
}

impl<Char: Copy> JsonParser<Char> {
    #[inline]
    pub unsafe fn check_raw_json(isolate: *mut Isolate, source: Handle<String>) -> bool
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
        *const Char: CompareCharsEqualUnsigned<u8>,
    {
        rt::temp!(t, Self);
        <Self as Construct>::construct(
            t.p(),
            isolate,
            source,
            optional_2::<ScriptDetails, OptionalMoveBaseScriptDetails>::from_nullopt_t(NULLOPT),
        );
        Self::parse_raw_json(t.live())
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self) { (*this).cursor = (*this).cursor.add(1); }

    #[inline]
    pub unsafe fn next_character(this: *mut Self) -> u32
    where
        Self: CurrentCharacter,
    {
        Self::advance(this);
        <Self as CurrentCharacter>::current_character(this)
    }

    #[inline]
    pub unsafe fn consume(this: *mut Self, token: JsonToken) { Self::advance(this); }

    #[inline(always)]
    pub unsafe fn is_next_token_2(this: *const Self, cursor: *const Char) -> bool { cursor == (*this).end }

    #[inline(always)]
    pub unsafe fn check<const TOKEN: u8, const N: u8, const M: u16>(this: *mut Self) -> bool
    where
        Self: Check<Char, TOKEN, N, M>,
    {
        rt::scoped!(LocalCursor<Char>, cursor = LocalCursor::<Char>::new(&raw mut (*this).cursor));
        <Self as Check<Char, TOKEN, N, M>>::check(this, &raw mut cursor)
    }

    #[inline]
    pub unsafe fn expect<const TOKEN: u8>(this: *mut Self, error_message: optional<MessageTemplate>) -> bool
    where
        *const Char: CompareCharsEqualUnsigned<u8>,
        Self: GetErrorMessageWithEllipses + CalculateFileLocation,
    {
        if Self::peek(this) as u8 == TOKEN {
            Self::advance(this);
            return true;
        }
        Self::report_unexpected_token(this, Self::peek(this), error_message);
        false
    }

    #[inline(always)]
    pub unsafe fn expect_next<const TOKEN: u8, const N: u8, const M: u16>(
        this: *mut Self,
        error_message: optional<MessageTemplate>,
    ) -> bool
    where
        Self: ExpectNext<Char, TOKEN, N, M>,
    {
        rt::scoped!(LocalCursor<Char>, cursor = LocalCursor::<Char>::new(&raw mut (*this).cursor));
        <Self as ExpectNext<Char, TOKEN, N, M>>::expect_next(this, &raw mut cursor, error_message)
    }

    #[inline(always)]
    pub unsafe fn scan_literal<const N: usize>(this: *mut Self, s: *const [i8; N]) -> bool
    where
        Self: ScanLiteral<Char, N>,
    {
        rt::scoped!(LocalCursor<Char>, cursor = LocalCursor::<Char>::new(&raw mut (*this).cursor));
        <Self as ScanLiteral<Char, N>>::scan_literal(this, &raw mut cursor, s)
    }

    #[inline]
    pub unsafe fn get_key_chars(this: *mut Self, key: JsonString) -> ConstVector<Char> {
        // For escaped keys the source range starting at `key.start()` holds the raw
        // (undecoded) characters while `key.length()` is the decoded length, so the
        // bytes here do not represent the actual decoded key. Return an empty
        // vector to signal that the byte-compare transition fast path must be
        // skipped (see JSDataObjectBuilder::try_fast_transition_to_property_key).
        if key.has_escape() {
            return ConstVector::new();
        }
        ConstVector::with_data((*this).chars.offset(key.start() as isize), key.length() as usize)
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate) }

    #[inline]
    pub unsafe fn roots(this: *mut Self) -> ReadOnlyRoots { ReadOnlyRoots::from_isolate((*this).isolate) }

    #[inline]
    pub unsafe fn object_constructor(this: *mut Self) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::from_handle((*this).object_constructor)
    }

    #[inline]
    pub unsafe fn update_pointers<T: Copy>(this: *mut Self)
    where
        T: GetChars<Char>,
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let chars = <T as GetChars<Char>>::get_chars(
            cast::<Handle<String>, Handle<T>, T, String>((*this).source).arrow().arrow(),
            no_gc,
        ) as *const Char;
        if (*this).chars != chars {
            let position = rt::ptr_diff((*this).cursor, (*this).chars) as usize;
            let length = rt::ptr_diff((*this).end, (*this).chars) as usize;
            (*this).chars = chars;
            (*this).cursor = (*this).chars.add(position);
            (*this).end = (*this).chars.add(length);
        }
    }

    #[inline]
    pub unsafe fn is_at_end(this: *const Self) -> bool { (*this).cursor == (*this).end }

    #[inline]
    pub unsafe fn remaining_chars(this: *const Self) -> usize { rt::ptr_diff((*this).end, (*this).cursor) as usize }

    #[inline]
    pub unsafe fn position(this: *const Self) -> u32 { rt::ptr_diff((*this).cursor, (*this).chars) as u32 }

    pub unsafe fn is_special_string(this: *mut Self) -> bool
    where
        *const Char: CompareCharsEqualUnsigned<u8>,
    {
        // The special cases are undefined, NaN, Infinity, and {} being passed to the
        // parse method
        let offset: i32 = if is_sliced_string_heap_object((*this).original_source.deref().base) {
            SlicedString::offset(
                cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>((*this).original_source.deref())
                    .arrow(),
            )
        } else {
            0
        };
        let length = String::length((*this).original_source.arrow().arrow()) as usize;
        match length {
            15 => compare_chars_equal_i8::<Char>(
                (*this).chars.offset(offset as isize),
                c"[object Object]".as_ptr(),
                size_of::<[i8; 16]>() - 1,
            ),
            9 => compare_chars_equal_i8::<Char>(
                (*this).chars.offset(offset as isize),
                c"undefined".as_ptr(),
                size_of::<[i8; 10]>() - 1,
            ),
            8 => compare_chars_equal_i8::<Char>(
                (*this).chars.offset(offset as isize),
                c"Infinity".as_ptr(),
                size_of::<[i8; 9]>() - 1,
            ),
            3 => compare_chars_equal_i8::<Char>(
                (*this).chars.offset(offset as isize),
                c"NaN".as_ptr(),
                size_of::<[i8; 4]>() - 1,
            ),
            _ => false,
        }
    }

    pub unsafe fn look_up_error_message_for_json_token(
        this: *mut Self,
        token: JsonToken,
        arg: *mut DirectHandle<Object>,
        arg2: *mut DirectHandle<Object>,
        pos: i32,
    ) -> MessageTemplate
    where
        *const Char: CompareCharsEqualUnsigned<u8>,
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
                if Self::is_special_string(this) {
                    *arg = DirectHandle::<Object>::from_handle_string((*this).original_source);
                    message = MessageTemplate::JsonParseShortString;
                } else {
                    message =
                        <Self as GetErrorMessageWithEllipses>::get_error_message_with_ellipses(this, arg, arg2, pos);
                }
            }
        }
        message
    }

    /// Mark that a parsing error has happened at the current token.
    pub unsafe fn report_unexpected_token(
        this: *mut Self,
        token: JsonToken,
        mut error_message: optional<MessageTemplate>,
    ) where
        *const Char: CompareCharsEqualUnsigned<u8>,
        Self: GetErrorMessageWithEllipses + CalculateFileLocation,
    {
        // Some exception (for example stack overflow) was already thrown.
        if Isolate::has_exception((*this).isolate) {
            return;
        }
        // Parse failed. Current character is the unexpected token.
        let factory = Self::factory(this);
        let offset: i32 = if is_sliced_string_heap_object((*this).original_source.deref().base) {
            SlicedString::offset(
                cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>((*this).original_source.deref())
                    .arrow(),
            )
        } else {
            0
        };
        let pos = (Self::position(this) as i32).wrapping_sub(offset);
        let mut arg = DirectHandle::<Object>::new();
        let mut arg2 = DirectHandle::<Object>::new();
        let mut arg3 = DirectHandle::<Object>::new();
        let message: MessageTemplate = if error_message.to_bool() {
            *optional::<MessageTemplate>::value_mut(&raw mut error_message)
        } else {
            Self::look_up_error_message_for_json_token(this, token, &raw mut arg, &raw mut arg2, pos)
        };
        if arg.is_null() && !matches!(message, MessageTemplate::JsonParseUnexpectedEOS) {
            arg = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(pos),
                Self::isolate(this),
            ));
            <Self as CalculateFileLocation>::calculate_file_location(this, &raw mut arg2, &raw mut arg3);
        }
        let script = FactoryBase::<Factory>::new_script(
            factory as *mut FactoryBase<Factory>,
            DirectHandleUndefinedString::from_handle_string((*this).original_source),
            ScriptEventType::Create,
        );
        if OptionalStorageBaseScriptDetails::has_value_3(&raw const (*this).script_details.base.base.base.base.base) {
            let details = optional_2::<ScriptDetails, OptionalMoveBaseScriptDetails>::value_mut_4(
                &raw mut (*this).script_details,
            ) as *const ScriptDetails;
            Script::set_origin_options(script.arrow().arrow(), (*details).origin_options);
            let mut no_gc = PerThreadAssertScopeEmpty::<false>::new();
            set_script_fields_from_details((*this).isolate, script.deref(), details, &raw mut no_gc);
        } else {
            rt::local!(it = DebuggableStackFrameIterator::construct((*this).isolate));
            if !DebuggableStackFrameIterator::done(it) && DebuggableStackFrameIterator::is_javascript(it) {
                rt::object!(FrameSummary, summary = DebuggableStackFrameIterator::get_top_valid_frame(it));
                Script::set_eval_from_shared(
                    script.arrow().arrow(),
                    JSFunction::shared(
                        JavaScriptFrameSummary::function(FrameSummary::as_java_script(summary)).arrow().arrow(),
                    ),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                if is_script(FrameSummary::script(summary).deref_object()) {
                    Script::set_origin_options(
                        script.arrow().arrow(),
                        Script::origin_options(
                            cast::<TaggedObject, Tagged<Script>, Script, Object>(
                                FrameSummary::script(summary).deref_object(),
                            )
                            .arrow(),
                        ),
                    );
                }
            }
        }
        // We should sent compile error event because we compile JSON object in
        // separated source file.
        Debug::on_compile_error(Isolate::debug(Self::isolate(this)), DirectHandle::<Script>::from_handle(script));
        rt::local!(location = MessageLocation::construct_with_script(script, pos, pos.wrapping_add(1)));
        let mut args: [DirectHandle<Object>; 3] = [arg, arg2, arg3];
        let mut num_args: usize = 0;
        while num_args < arraysize!(args) && !(*(&raw mut args as *mut DirectHandle<Object>).add(num_args)).is_null() {
            num_args += 1;
        }
        Isolate::throw_at(
            Self::isolate(this),
            DirectHandle::<JSObject>::from_handle(Factory::new_syntax_error_with_args_object(
                factory,
                message,
                vector_of_with_size::<*mut DirectHandle<Object>, Vector<DirectHandle<Object>>>(
                    &raw mut args as *mut DirectHandle<Object>,
                    num_args,
                )
                .to_object_direct_handle_vector(),
            )),
            location,
        );
        // Move the cursor to the end so we won't be able to proceed parsing.
        (*this).cursor = (*this).end;
    }

    /// Mark that a parsing error has happened at the current character.
    pub unsafe fn report_unexpected_character(this: *mut Self, c: u32)
    where
        *const Char: CompareCharsEqualUnsigned<u8>,
        Self: GetErrorMessageWithEllipses + CalculateFileLocation,
    {
        let mut token = JsonToken::ILLEGAL;
        if c == END_OF_STRING {
            token = JsonToken::EOS;
        } else if c <= Latin1::MAX_CHAR as u32 {
            token = *(ONE_CHAR_JSON_TOKENS.p() as *const JsonToken).offset(c as isize);
        }
        Self::report_unexpected_token(
            this,
            token,
            optional::<MessageTemplate>::from_nullopt_t_message_template(NULLOPT),
        );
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
        this: *mut Self,
        should_track_json_source: bool,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: GetTokenForCharacter,
        Self: MakeString
            + ScanJsonString
            + ParseJsonNumberAsDoubleOrSmi
            + Check<Char, { JsonToken::RBRACE as u8 }, N, M>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter
            + Check<Char, { JsonToken::COLON as u8 }, K, L>
            + Check<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + Check<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + Check<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + ParseFastJsonObjectProperties<Char>
            + ExpectNext<Char, { JsonToken::EOS as u8 }, 0, 0>,
        *const Char: CompareCharsEqualUnsigned<u8>,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
        JsonContinuation<Char>: Type,
        *const u8: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        let mut result = Handle::<Object>::new();
        if should_track_json_source {
            if !Self::parse_json_value_should_track_json_source::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(this)
                .to(&raw mut result)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        } else if !Self::parse_json_value_recursive::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
            this,
            Handle::<Map>::new(),
        )
        .to(&raw mut result)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !Self::expect_next::<{ JsonToken::EOS as u8 }, 0, 0>(
            this,
            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseUnexpectedNonWhiteSpaceCharacter),
        ) {
            return MaybeHandle::<Object>::new();
        }
        if Isolate::has_exception((*this).isolate) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle::<Object>(result)
    }

    #[inline(always)]
    pub unsafe fn peek(this: *const Self) -> JsonToken {
        // Check that the next token was scanned before using peek().
        (*this).next
    }

    /// The JSON lexical grammar is specified in the ECMA_SCRIPT 5 standard,
    /// section 15.12.1.1. The only allowed whitespace characters between tokens
    /// are tab, carriage-return, newline and space.
    pub unsafe fn get_next_non_whitespace_token(this: *mut Self)
    where
        Char: GetTokenForCharacter,
    {
        let mut local_next = JsonToken::EOS;
        (*this).cursor = find_if_2::<Char, GetNextNonWhitespaceTokenClosure<Char>>(
            (*this).cursor,
            (*this).end,
            GetNextNonWhitespaceTokenClosure::<Char> { local_next: &raw mut local_next, _of: std::marker::PhantomData },
        );
        (*this).next = local_next;
    }

    pub unsafe fn scan_unicode_character(this: *mut Self) -> u32
    where
        Self: CurrentCharacter,
    {
        let mut value: u32 = 0;
        for _ in 0..4i32 {
            let digit = hex_value(Self::next_character(this));
            if digit < 0 {
                return INVALID_UNICODE_CHARACTER;
            }
            value = value.wrapping_mul(16).wrapping_add(digit as u32);
        }
        value
    }

    /// Parse any JSON value.
    pub unsafe fn scan_json_property_key(this: *mut Self, cont: *mut JsonContinuation<Char>) -> JsonString
    where
        Self: CurrentCharacter + ScanJsonString,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
    {
        let start = (*this).cursor;
        let mut first = <Self as CurrentCharacter>::current_character(this);
        if first == 92 && Self::next_character(this) == b'u' as u32 {
            first = Self::scan_unicode_character(this);
        }
        if is_decimal_digit(first) {
            if first == b'0' as u32 {
                if Self::next_character(this) == b'"' as u32 {
                    Self::advance(this);
                    // Record element information.
                    (*cont).elements = (*cont).elements.wrapping_add(1);
                    return JsonString::with_index(0);
                }
            } else {
                let mut index = first.wrapping_sub(b'0' as u32);
                loop {
                    (*this).cursor = find_if_2::<Char, ScanJsonPropertyKeyClosure<Char>>(
                        (*this).cursor.add(1),
                        (*this).end,
                        ScanJsonPropertyKeyClosure::<Char> { index: &raw mut index, _of: std::marker::PhantomData },
                    );
                    if <Self as CurrentCharacter>::current_character(this) == b'"' as u32 {
                        Self::advance(this);
                        // Record element information.
                        (*cont).elements = (*cont).elements.wrapping_add(1);
                        (*cont).max_index = (*cont).max_index.max(index);
                        return JsonString::with_index(index);
                    }
                    if <Self as CurrentCharacter>::current_character(this) == 92
                        && Self::next_character(this) == b'u' as u32
                    {
                        let c = Self::scan_unicode_character(this);
                        if is_decimal_digit(c) && try_add_array_index_char_u32(&raw mut index, c) {
                            continue;
                        }
                    }
                    break;
                }
            }
        }
        // Reset cursor to start if the key is not an index.
        (*this).cursor = start;
        <Self as ScanJsonString>::scan_json_string(this, true)
    }

    pub unsafe fn build_json_object(
        this: *mut Self,
        cont: *const JsonContinuation<Char>,
        mut feedback: DirectHandle<Map>,
    ) -> Handle<JSObject>
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
        Self: MakeString,
    {
        let mut feedback_was_deprecated = false;
        if !feedback.is_null() && Map::is_deprecated(feedback.arrow().arrow().arrow()) {
            feedback = Map::update((*this).isolate, feedback);
            feedback_was_deprecated = true;
        }
        let start = JsonContinuation::<Char>::index(cont);
        let length =
            <SmallVector<JsonProperty, 32>>::size(&raw const (*this).property_stack).wrapping_sub(start) as i32;
        let named_length = length.wrapping_sub((*cont).elements as i32);
        // Fast path for homogeneous object arrays:
        // If ParseJsonObjectProperties<FastIterableState::JsonFast> matched all
        // property keys against the feedback map in exact sequence without any
        // trailing properties (fast_keys_matched == true) and the object contains no
        // indexed array elements (cont.elements == 0), we can bypass
        // JSDataObjectBuilder entirely.
        //
        // Note:
        // 1. If the original feedback map was deprecated, we must skip the fast path
        //    because fast_keys_matched was verified against the old map and the
        //    updated map may have a different descriptor layout or be a dictionary
        //    map.
        // 2. IsFastElementsKind(feedback->elements_kind()) is required because we
        //    initialize object->set_elements(empty_fixed_array()). An empty fixed
        //    array is a valid backing store for any fast elements kind when element
        //    capacity is 0, but is invalid for dictionary elements maps.
        if (*cont).fast_keys_matched
            && (*cont).elements == 0
            && !feedback.is_null()
            && !feedback_was_deprecated
            && is_fast_elements_kind(Map::elements_kind(feedback.arrow().arrow().arrow()))
        {
            // fast_keys_matched guarantees exact descriptor count alignment.
            let mut fast_path_valid = true;
            let descriptors = DirectHandle::<DescriptorArray>::with_object(
                Map::instance_descriptors(feedback.arrow().arrow().arrow()),
                (*this).isolate,
            );
            // Verify that every parsed property value satisfies the representation and
            // field type expected by the feedback map's descriptors.
            let mut extra_heap_numbers_needed: u32 = 0;
            for i in 0..length {
                let descriptor_index = InternalIndex::new(i as usize);
                let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), descriptor_index);
                // Fast iterable keys (JsonFast) are guaranteed to be in-object data
                // fields.
                let mut value = (*<SmallVector<JsonProperty, 32>>::index(
                    &raw mut (*this).property_stack,
                    start.wrapping_add(i as usize),
                ))
                .value
                .deref_object();
                let rep = details.representation();
                if !Object::fits_representation(value, rep, true) {
                    fast_path_valid = false;
                    break;
                }
                if rep.is_heap_object()
                    && !FieldType::now_contains_tagged(
                        DescriptorArray::get_field_type(descriptors.arrow().arrow().arrow(), descriptor_index),
                        value,
                    )
                {
                    fast_path_valid = false;
                    break;
                }
                if rep.is_double() {
                    if is_smi_object(value) {
                        extra_heap_numbers_needed = extra_heap_numbers_needed.wrapping_add(1);
                    }
                }
            }
            if fast_path_valid {
                // Create a folded mutable HeapNumber allocation area before allocating
                // the object -- this ensures that there is no allocation between the
                // object allocation and its initial fields being initialized, where the
                // verifier would see invalid double field state.
                let mut hn_allocation =
                    FoldedMutableHeapNumberAllocation::new((*this).isolate, extra_heap_numbers_needed);
                let object = Factory::new_js_object_from_map(
                    Self::factory(this),
                    feedback,
                    AllocationType::Young,
                    MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
                    NewJSObjectType::NoEmbedderFieldsAndNoApiWrapper,
                );
                let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                let raw_object = object.deref();
                let roots = ReadOnlyRoots::from_isolate((*this).isolate);
                JSObject::set_elements(
                    raw_object.arrow(),
                    <Tagged<FixedArrayBase>>::from_tagged_fixed_array(roots.empty_fixed_array()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                rt::scoped!(
                    FoldedMutableHeapNumberAllocator,
                    hn_allocator =
                        FoldedMutableHeapNumberAllocator::new((*this).isolate, &raw mut hn_allocation, no_gc)
                );
                let mut current_property_offset = JSObject::get_in_object_property_offset(raw_object.arrow(), 0);
                for i in 0..length {
                    let mut value = (*<SmallVector<JsonProperty, 32>>::index(
                        &raw mut (*this).property_stack,
                        start.wrapping_add(i as usize),
                    ))
                    .value
                    .deref_object();
                    let details = DescriptorArray::get_details(
                        descriptors.arrow().arrow().arrow(),
                        InternalIndex::new(i as usize),
                    );
                    if details.representation().is_double() {
                        if is_smi_object(value) {
                            TaggedObject::assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::allocate(
                                    &raw mut hn_allocator,
                                    Float64::from_maybe_nan(Smi::to_int(value) as f64),
                                )
                                .base
                                .base,
                            );
                        }
                    }
                    let index = FieldIndex::for_in_object_offset(current_property_offset, FieldIndexEncoding::Tagged);
                    JSObject::raw_fast_inobject_property_at_put(
                        raw_object.arrow(),
                        index,
                        value,
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                    current_property_offset = current_property_offset.wrapping_add(TAGGED_SIZE);
                }
                return object;
            }
        }
        let mut elements_kind = ElementsKind::HOLEY_ELEMENTS;
        // First store the elements.
        let elements: Handle<FixedArrayBase> = if (*cont).elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if should_convert_to_slow_elements((*cont).elements, (*cont).max_index.wrapping_add(1)) {
                let elms = HashTable::<NumberDictionary, NumberDictionaryShape>::make(
                    (*this).isolate,
                    (*cont).elements,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                );
                for i in 0..length {
                    let property = <SmallVector<JsonProperty, 32>>::index(
                        &raw mut (*this).property_stack,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::from_handle((*property).value);
                    NumberDictionary::unchecked_set(
                        (*this).isolate,
                        DirectHandle::<NumberDictionary>::from_handle(elms),
                        index,
                        value,
                    );
                }
                HashTableBase::set_initial_number_of_elements(
                    elms.arrow().arrow() as *mut HashTableBase,
                    (*cont).elements as i32,
                );
                NumberDictionary::update_max_number_key(
                    elms.arrow().arrow(),
                    (*cont).max_index,
                    DirectHandle::<JSObject>::from_handle(Handle::<JSObject>::null()),
                );
                elements_kind = ElementsKind::DICTIONARY_ELEMENTS;
                Handle::<FixedArrayBase>::from_handle::<NumberDictionary>(elms)
            } else {
                let elms = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*cont).max_index.wrapping_add(1),
                    AllocationType::Young,
                );
                let raw_elements = elms.deref();
                for i in 0..length {
                    let property = <SmallVector<JsonProperty, 32>>::index(
                        &raw mut (*this).property_stack,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::from_handle((*property).value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        raw_elements.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        index,
                        value.deref_object(),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                }
                Handle::<FixedArrayBase>::from_handle::<FixedArray>(elms)
            }
        } else {
            Handle::<FixedArrayBase>::from_handle::<FixedArray>(FactoryBase::<Factory>::empty_fixed_array(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ))
        };
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        rt::local!(
            js_data_object_builder = JSDataObjectBuilder::construct(
                (*this).isolate,
                elements_kind,
                named_length,
                feedback,
                HeapNumberMode::HeapNumbersGuaranteedUniquelyOwned
            )
        );
        let mut it = NamedPropertyIterator::<Char>::new(
            this,
            <SmallVector<JsonProperty, 32>>::begin(&raw mut (*this).property_stack).add(start),
            <SmallVector<JsonProperty, 32>>::end(&raw mut (*this).property_stack),
        );
        JSDataObjectBuilder::build_from_iterator::<Char>(
            js_data_object_builder,
            &raw mut it,
            MaybeDirectHandle::<FixedArrayBase>::from_handle::<FixedArrayBase>(elements),
        )
    }

    pub unsafe fn build_json_object_should_track_json_source(
        this: *mut Self,
        cont: *const JsonContinuation<Char>,
        mut feedback: DirectHandle<Map>,
    ) -> Handle<JSObject>
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
        Self: MakeString,
    {
        let mut feedback_was_deprecated = false;
        if !feedback.is_null() && Map::is_deprecated(feedback.arrow().arrow().arrow()) {
            feedback = Map::update((*this).isolate, feedback);
            feedback_was_deprecated = true;
        }
        let start = JsonContinuation::<Char>::index(cont);
        let length =
            <SmallVector<JsonProperty, 32>>::size(&raw const (*this).property_stack).wrapping_sub(start) as i32;
        let named_length = length.wrapping_sub((*cont).elements as i32);
        // Fast path for homogeneous object arrays:
        // If ParseJsonObjectProperties<FastIterableState::JsonFast> matched all
        // property keys against the feedback map in exact sequence without any
        // trailing properties (fast_keys_matched == true) and the object contains no
        // indexed array elements (cont.elements == 0), we can bypass
        // JSDataObjectBuilder entirely.
        //
        // Note:
        // 1. If the original feedback map was deprecated, we must skip the fast path
        //    because fast_keys_matched was verified against the old map and the
        //    updated map may have a different descriptor layout or be a dictionary
        //    map.
        // 2. IsFastElementsKind(feedback->elements_kind()) is required because we
        //    initialize object->set_elements(empty_fixed_array()). An empty fixed
        //    array is a valid backing store for any fast elements kind when element
        //    capacity is 0, but is invalid for dictionary elements maps.
        if (*cont).fast_keys_matched
            && (*cont).elements == 0
            && !feedback.is_null()
            && !feedback_was_deprecated
            && is_fast_elements_kind(Map::elements_kind(feedback.arrow().arrow().arrow()))
        {
            // fast_keys_matched guarantees exact descriptor count alignment.
            let mut fast_path_valid = true;
            let descriptors = DirectHandle::<DescriptorArray>::with_object(
                Map::instance_descriptors(feedback.arrow().arrow().arrow()),
                (*this).isolate,
            );
            // Verify that every parsed property value satisfies the representation and
            // field type expected by the feedback map's descriptors.
            let mut extra_heap_numbers_needed: u32 = 0;
            for i in 0..length {
                let descriptor_index = InternalIndex::new(i as usize);
                let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), descriptor_index);
                // Fast iterable keys (JsonFast) are guaranteed to be in-object data
                // fields.
                let mut value = (*<SmallVector<JsonProperty, 32>>::index(
                    &raw mut (*this).property_stack,
                    start.wrapping_add(i as usize),
                ))
                .value
                .deref_object();
                let rep = details.representation();
                if !Object::fits_representation(value, rep, true) {
                    fast_path_valid = false;
                    break;
                }
                if rep.is_heap_object()
                    && !FieldType::now_contains_tagged(
                        DescriptorArray::get_field_type(descriptors.arrow().arrow().arrow(), descriptor_index),
                        value,
                    )
                {
                    fast_path_valid = false;
                    break;
                }
                if rep.is_double() {
                    extra_heap_numbers_needed = extra_heap_numbers_needed.wrapping_add(1);
                }
            }
            if fast_path_valid {
                // Create a folded mutable HeapNumber allocation area before allocating
                // the object -- this ensures that there is no allocation between the
                // object allocation and its initial fields being initialized, where the
                // verifier would see invalid double field state.
                let mut hn_allocation =
                    FoldedMutableHeapNumberAllocation::new((*this).isolate, extra_heap_numbers_needed);
                let object = Factory::new_js_object_from_map(
                    Self::factory(this),
                    feedback,
                    AllocationType::Young,
                    MaybeDirectHandle::<AllocationSite>::from_direct_handle(DirectHandle::<AllocationSite>::null()),
                    NewJSObjectType::NoEmbedderFieldsAndNoApiWrapper,
                );
                let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                let raw_object = object.deref();
                let roots = ReadOnlyRoots::from_isolate((*this).isolate);
                JSObject::set_elements(
                    raw_object.arrow(),
                    <Tagged<FixedArrayBase>>::from_tagged_fixed_array(roots.empty_fixed_array()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                rt::scoped!(
                    FoldedMutableHeapNumberAllocator,
                    hn_allocator =
                        FoldedMutableHeapNumberAllocator::new((*this).isolate, &raw mut hn_allocation, no_gc)
                );
                let mut current_property_offset = JSObject::get_in_object_property_offset(raw_object.arrow(), 0);
                for i in 0..length {
                    let mut value = (*<SmallVector<JsonProperty, 32>>::index(
                        &raw mut (*this).property_stack,
                        start.wrapping_add(i as usize),
                    ))
                    .value
                    .deref_object();
                    let details = DescriptorArray::get_details(
                        descriptors.arrow().arrow().arrow(),
                        InternalIndex::new(i as usize),
                    );
                    if details.representation().is_double() {
                        if is_smi_object(value) {
                            TaggedObject::assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::allocate(
                                    &raw mut hn_allocator,
                                    Float64::from_maybe_nan(Smi::to_int(value) as f64),
                                )
                                .base
                                .base,
                            );
                        } else {
                            TaggedObject::assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::allocate(
                                    &raw mut hn_allocator,
                                    Float64::from_maybe_nan(Object::number_value_object(value)),
                                )
                                .base
                                .base,
                            );
                        }
                    }
                    let index = FieldIndex::for_in_object_offset(current_property_offset, FieldIndexEncoding::Tagged);
                    JSObject::raw_fast_inobject_property_at_put(
                        raw_object.arrow(),
                        index,
                        value,
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                    current_property_offset = current_property_offset.wrapping_add(TAGGED_SIZE);
                }
                return object;
            }
        }
        let mut elements_kind = ElementsKind::HOLEY_ELEMENTS;
        // First store the elements.
        let elements: Handle<FixedArrayBase> = if (*cont).elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if should_convert_to_slow_elements((*cont).elements, (*cont).max_index.wrapping_add(1)) {
                let elms = HashTable::<NumberDictionary, NumberDictionaryShape>::make(
                    (*this).isolate,
                    (*cont).elements,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                );
                for i in 0..length {
                    let property = <SmallVector<JsonProperty, 32>>::index(
                        &raw mut (*this).property_stack,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::from_handle((*property).value);
                    NumberDictionary::unchecked_set(
                        (*this).isolate,
                        DirectHandle::<NumberDictionary>::from_handle(elms),
                        index,
                        value,
                    );
                }
                HashTableBase::set_initial_number_of_elements(
                    elms.arrow().arrow() as *mut HashTableBase,
                    (*cont).elements as i32,
                );
                NumberDictionary::update_max_number_key(
                    elms.arrow().arrow(),
                    (*cont).max_index,
                    DirectHandle::<JSObject>::from_handle(Handle::<JSObject>::null()),
                );
                elements_kind = ElementsKind::DICTIONARY_ELEMENTS;
                Handle::<FixedArrayBase>::from_handle::<NumberDictionary>(elms)
            } else {
                let elms = FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*cont).max_index.wrapping_add(1),
                    AllocationType::Young,
                );
                let raw_elements = elms.deref();
                for i in 0..length {
                    let property = <SmallVector<JsonProperty, 32>>::index(
                        &raw mut (*this).property_stack,
                        start.wrapping_add(i as usize),
                    ) as *const JsonProperty;
                    if !(*property).string.is_index() {
                        continue;
                    }
                    let index = (*property).string.index();
                    let mut value = DirectHandle::<Object>::from_handle((*property).value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        raw_elements.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        index,
                        value.deref_object(),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                }
                Handle::<FixedArrayBase>::from_handle::<FixedArray>(elms)
            }
        } else {
            Handle::<FixedArrayBase>::from_handle::<FixedArray>(FactoryBase::<Factory>::empty_fixed_array(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ))
        };
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        rt::local!(
            js_data_object_builder = JSDataObjectBuilder::construct(
                (*this).isolate,
                elements_kind,
                named_length,
                feedback,
                HeapNumberMode::NormalHeapNumbers
            )
        );
        let mut it = NamedPropertyIterator::<Char>::new(
            this,
            <SmallVector<JsonProperty, 32>>::begin(&raw mut (*this).property_stack).add(start),
            <SmallVector<JsonProperty, 32>>::end(&raw mut (*this).property_stack),
        );
        JSDataObjectBuilder::build_from_iterator::<Char>(
            js_data_object_builder,
            &raw mut it,
            MaybeDirectHandle::<FixedArrayBase>::from_handle::<FixedArrayBase>(elements),
        )
    }

    pub unsafe fn build_json_array(this: *mut Self, start: usize) -> Handle<Object> {
        let length =
            SmallVectorObjectHandleAllocator128::size(&raw const (*this).element_stack).wrapping_sub(start) as u32;
        let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
        let mut i = start;
        while i < SmallVectorObjectHandleAllocator128::size(&raw const (*this).element_stack) {
            let value = (*SmallVectorObjectHandleAllocator128::index(&raw mut (*this).element_stack, i)).deref_object();
            if is_heap_object(value) {
                if is_heap_number_heap_object(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value)) {
                    kind = ElementsKind::PACKED_DOUBLE_ELEMENTS;
                } else {
                    kind = ElementsKind::PACKED_ELEMENTS;
                    break;
                }
            }
            i += 1;
        }
        rt::scoped!(HandleScope, inner_scope = HandleScope::new(Self::isolate(this)));
        let elements: Handle<FixedArrayBase> = if matches!(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
            FixedDoubleArray::make_isolate::<Char>(
                Self::isolate(this),
                length,
                JsonParserBuildJsonArrayClosure::<Char> { this_: this, start },
                AllocationType::Young,
            )
        } else {
            Handle::<FixedArrayBase>::from_handle::<FixedArray>(FixedArray::make_isolate_2::<Char>(
                Self::isolate(this),
                length,
                JsonParserBuildJsonArrayClosure_2::<Char> { this_: this, start },
                AllocationType::Young,
                AllocationHint::new(),
            ))
        };
        Handle::from_handle::<JSArray>(HandleScope::close_and_escape::<JSArray>(
            &raw mut inner_scope,
            Factory::new_js_array_with_elements_u32(
                Self::factory(this),
                DirectHandle::<FixedArrayBase>::from_handle(elements),
                kind,
                length,
                AllocationType::Young,
            ),
        ))
    }

    /// Parse rawJSON value.
    pub unsafe fn parse_raw_json(this: *mut Self) -> bool
    where
        Char: GetTokenForCharacter,
        Self: ScanJsonString
            + ParseJsonNumberAsDoubleOrSmi
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter,
        *const Char: CompareCharsEqualUnsigned<u8>,
    {
        if Self::is_at_end(this) {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_syntax_error(Isolate::factory((*this).isolate), MessageTemplate::InvalidRawJsonValue)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        (*this).next = <Char as GetTokenForCharacter>::get_token_for_character(*(*this).cursor);
        match Self::peek(this) {
            JsonToken::STRING => {
                Self::consume(this, JsonToken::STRING);
                <Self as ScanJsonString>::scan_json_string(this, false);
            }
            JsonToken::NUMBER => {
                Self::parse_json_number(this);
            }
            JsonToken::TRUE_LITERAL => {
                Self::scan_literal::<5>(this, rt::literal(b"true\0"));
            }
            JsonToken::FALSE_LITERAL => {
                Self::scan_literal::<6>(this, rt::literal(b"false\0"));
            }
            JsonToken::NULL_LITERAL => {
                Self::scan_literal::<5>(this, rt::literal(b"null\0"));
            }
            _ => {
                Self::report_unexpected_character(this, <Self as CurrentCharacter>::current_character(this));
                return false;
            }
        }
        if Isolate::has_exception((*this).isolate) {
            return false;
        }
        if (*this).cursor != (*this).end {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_syntax_error(Isolate::factory((*this).isolate), MessageTemplate::InvalidRawJsonValue)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        true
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
        this: *mut Self,
        feedback: Handle<Map>,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: GetTokenForCharacter,
        Self: ParseJsonNumberAsDoubleOrSmi
            + MakeString
            + ScanJsonString
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + Check<Char, { JsonToken::RBRACE as u8 }, N, M>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter
            + Check<Char, { JsonToken::COLON as u8 }, K, L>
            + Check<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + Check<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + Check<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + ParseFastJsonObjectProperties<Char>,
        *const Char: CompareCharsEqualUnsigned<u8>,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
        JsonContinuation<Char>: Type,
        *const u8: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        Self::get_next_non_whitespace_token(this);
        match Self::peek(this) {
            JsonToken::NUMBER => MaybeHandle::<Object>::from_handle::<Object>(Self::parse_json_number(this)),
            JsonToken::STRING => {
                Self::consume(this, JsonToken::STRING);
                MaybeHandle::<Object>::from_handle::<String>(<Self as MakeString>::make_string(
                    this,
                    &<Self as ScanJsonString>::scan_json_string(this, false),
                    Handle::<String>::new(),
                ))
            }
            JsonToken::TRUE_LITERAL => {
                Self::scan_literal::<5>(this, rt::literal(b"true\0"));
                MaybeHandle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ))
            }
            JsonToken::FALSE_LITERAL => {
                Self::scan_literal::<6>(this, rt::literal(b"false\0"));
                MaybeHandle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ))
            }
            JsonToken::NULL_LITERAL => {
                Self::scan_literal::<5>(this, rt::literal(b"null\0"));
                MaybeHandle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ))
            }
            JsonToken::LBRACE => {
                Self::parse_json_object::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(this, feedback)
            }
            JsonToken::LBRACK => Self::parse_json_array::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(this),
            JsonToken::COLON
            | JsonToken::COMMA
            | JsonToken::ILLEGAL
            | JsonToken::RBRACE
            | JsonToken::RBRACK
            | JsonToken::EOS => {
                Self::report_unexpected_character(this, <Self as CurrentCharacter>::current_character(this));
                // Pop the continuation stack to correctly tear down handle scopes.
                MaybeHandle::<Object>::new()
            }
            JsonToken::WHITESPACE => unreachable!(),
        }
    }

    #[inline(always)]
    pub unsafe fn expect_next_local_cursor<const TOKEN: u8, const N: u8, const M: u16>(
        this: *mut Self,
        cursor: *mut LocalCursor<Char>,
        error_message: optional<MessageTemplate>,
    ) -> bool
    where
        Self: Check<Char, TOKEN, N, M> + GetErrorMessageWithEllipses + CalculateFileLocation,
        *const Char: CompareCharsEqualUnsigned<u8>,
    {
        if <Self as Check<Char, TOKEN, N, M>>::check(this, cursor) {
            return true;
        }
        LocalCursor::<Char>::release(cursor);
        Self::report_unexpected_token(this, Self::peek(this), error_message);
        false
    }

    #[inline(always)]
    pub unsafe fn fast_key_match_json_string(
        this: *mut Self,
        key_chars: *const u8,
        key_length: u32,
        scanned_key: JsonString,
    ) -> bool
    where
        *const u8: CompareCharsEqualUnsigned<Char>,
    {
        key_length == scanned_key.length()
            && compare_chars_equal::<u8, Char>(
                key_chars,
                (*this).chars.offset(scanned_key.start() as isize),
                key_length as usize,
            )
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
        this: *mut Self,
        key: *const JsonString,
    ) -> bool
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Self: Check<Char, { JsonToken::COLON as u8 }, N, M>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + ParseJsonNumberAsDoubleOrSmi
            + MakeString
            + ScanJsonString
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + Check<Char, { JsonToken::RBRACE as u8 }, K, L>
            + CurrentCharacter
            + Check<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + Check<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + Check<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + ParseFastJsonObjectProperties<Char>,
        *const Char: CompareCharsEqualUnsigned<u8>,
        Char: GetTokenForCharacter,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
        JsonContinuation<Char>: Type,
        *const u8: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        if !Self::expect_next::<{ JsonToken::COLON as u8 }, N, M>(
            this,
            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedColonAfterPropertyName),
        ) {
            return false;
        }
        let mut value = Handle::<Object>::new();
        if !Self::parse_json_value_recursive::<K, L, N, M, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(this, Handle::<Map>::new())
            .to_handle(&raw mut value)
        {
            return false;
        }
        <SmallVector<JsonProperty, 32>>::emplace_back_3::<*const JsonString, Handle<Object>, *mut Handle<Object>>(
            &raw mut (*this).property_stack,
            key,
            &raw mut value,
        );
        true
    }

    /// General number parser when an inline Smi scan in
    /// `parse_fast_json_property_value` encounters a decimal point, exponent, or >9
    /// digits starting at `start`.
    pub unsafe fn parse_general_json_number(this: *mut Self, start: *const Char) -> MaybeHandle<Object>
    where
        Self: ParseGeneralJsonNumberAsDoubleOrSmi<Char>,
    {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if <Self as ParseGeneralJsonNumberAsDoubleOrSmi<Char>>::parse_general_json_number_as_double_or_smi(
            this,
            &raw mut double_number,
            &raw mut smi_number,
            start,
        ) {
            return MaybeHandle::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                Self::factory(this) as *mut FactoryBase<Factory>,
                double_number,
            ));
        }
        if Isolate::has_exception((*this).isolate) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(smi_number), (*this).isolate))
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
        this: *mut Self,
        cont: *mut JsonContinuation<Char>,
        mut first_token_msg: MessageTemplate,
    ) -> bool
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Self: Check<Char, { JsonToken::STRING as u8 }, N, M>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter
            + ScanJsonString
            + Check<Char, { JsonToken::COLON as u8 }, K, L>
            + Check<Char, { JsonToken::COMMA as u8 }, N2, N2_2>
            + ParseJsonNumberAsDoubleOrSmi
            + MakeString
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + Check<Char, { JsonToken::RBRACE as u8 }, N2_3, N2_4>
            + Check<Char, { JsonToken::RBRACK as u8 }, N2_5, N2_6>
            + ParseFastJsonObjectProperties<Char>,
        *const Char: CompareCharsEqualUnsigned<u8>,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
        Char: GetTokenForCharacter,
        JsonContinuation<Char>: Type,
        *const u8: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        loop {
            if !Self::expect_next::<{ JsonToken::STRING as u8 }, N, M>(
                this,
                optional::<MessageTemplate>::from_v_ref(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName;
            let key = Self::scan_json_property_key(this, cont);
            if !Self::parse_json_property_value::<K, L, N2_3, N2_4, N2_5, N2_6, N2, N2_2, N, M>(this, &raw const key) {
                return false;
            }
            if !Self::check::<{ JsonToken::COMMA as u8 }, N2, N2_2>(this) {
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
        this: *mut Self,
        cont: *mut JsonContinuation<Char>,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Self: Check<Char, { JsonToken::STRING as u8 }, N, M>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter
            + ScanJsonString
            + Check<Char, { JsonToken::COLON as u8 }, K, L>
            + Check<Char, { JsonToken::COMMA as u8 }, N2, N2_2>
            + ParseJsonNumberAsDoubleOrSmi
            + MakeString
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + Check<Char, { JsonToken::RBRACE as u8 }, N2_3, N2_4>
            + Check<Char, { JsonToken::RBRACK as u8 }, N2_5, N2_6>
            + ParseFastJsonObjectProperties<Char>,
        *const Char: CompareCharsEqualUnsigned<u8>,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
        *const u8: CompareCharsEqualUnsigned<Char> + CompareCharsEqual<Char>,
        Char: GetTokenForCharacter,
        JsonContinuation<Char>: Type,
        *const u16: CompareCharsEqual<Char>,
    {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        loop {
            'next: {
                if !Self::expect_next::<{ JsonToken::STRING as u8 }, N, M>(
                    this,
                    optional::<MessageTemplate>::from_v_ref(first_token_msg),
                ) {
                    return false;
                }
                first_token_msg = MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName;
                let key = Self::scan_json_property_key(this, cont);
                // Indices don't participate in fast iterable key checks.
                if key.is_index() {
                    if !Self::parse_json_property_value::<K, L, N2_3, N2_4, N2_5, N2_6, N2, N2_2, N, M>(
                        this,
                        &raw const key,
                    ) {
                        return false;
                    }
                    break 'next;
                }
                // Check if the key is fast iterable.
                // Some of the checks below are not relevant for the parser, but are
                // requirements for fast iterable keys in general (e.g. for
                // JSON.stringify).
                let property_name = DescriptorArray::get_key(descriptors.arrow().arrow(), idx);
                let mut is_slow = key.has_escape();
                // Check that the property is enumerable and located in field.
                let details = DescriptorArray::get_details(descriptors.arrow().arrow(), idx);
                if details.is_dont_enum() || !matches!(details.location(), PropertyLocation::Field) {
                    is_slow = true;
                }
                // Symbol property keys are slow.
                if is_symbol_heap_object(property_name.base) {
                    is_slow = true;
                }
                let mut key_match = false;
                if !is_slow {
                    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                    // Property key is known to be fast so far, so it is guaranteed to
                    // be a string.
                    let expected_key = cast::<Tagged<Name>, Tagged<String>, String, Name>(property_name);
                    let key_map = HeapObject::map(expected_key.arrow() as *const HeapObject);
                    if is_two_byte_string_map(key_map) {
                        // Two-byte keys are slow.
                        is_slow = true;
                    } else {
                        let expected_chars = get_fast_key_chars((*this).isolate, expected_key, key_map, no_gc);
                        let key_length = String::length(expected_key.arrow());
                        key_match = Self::fast_key_match_json_string(this, expected_chars, key_length, key);
                    }
                }
                if is_slow {
                    // The key is not fast iterable. Mark it as slow in the descriptor
                    // array.
                    DescriptorArray::set_fast_iterable(descriptors.arrow().arrow(), FastIterableState::JsonSlow);
                }
                // Finish parsing the property.
                if !Self::parse_json_property_value::<K, L, N2_3, N2_4, N2_5, N2_6, N2, N2_2, N, M>(
                    this,
                    &raw const key,
                ) {
                    return false;
                }
                // If key is not fast iterable or doesn't match the feedback, we
                // continue on the slow-path.
                if is_slow || !key_match {
                    if Self::check::<{ JsonToken::COMMA as u8 }, N2, N2_2>(this) {
                        return Self::parse_slow_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                            this,
                            cont,
                            first_token_msg,
                        );
                    }
                    // No more properties to scan, we are done.
                    return true;
                }
                InternalIndex::inc(&raw mut idx);
            }
            if !(idx.lt(descriptors_end) && Self::check::<{ JsonToken::COMMA as u8 }, N2, N2_2>(this)) {
                break;
            }
        }
        // Additional, unknown properties. Scan them slow.
        if Self::check::<{ JsonToken::COMMA as u8 }, N2, N2_2>(this) {
            return Self::parse_slow_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                this,
                cont,
                first_token_msg,
            );
        }
        // All properties are fast iterable. Update DescriptorArray flags.
        let a = InternalIndex::new(DescriptorArray::number_of_descriptors(descriptors.arrow().arrow()) as usize);
        if idx.eq(a) {
            DescriptorArray::set_fast_iterable_if(
                descriptors.arrow().arrow(),
                FastIterableState::JsonFast,
                FastIterableState::Unknown,
            );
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
        this: *mut Self,
        feedback: Handle<Map>,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: GetTokenForCharacter,
        Self: MakeString
            + ScanJsonString
            + ParseJsonNumberAsDoubleOrSmi
            + Check<Char, { JsonToken::RBRACE as u8 }, N, M>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter
            + Check<Char, { JsonToken::COLON as u8 }, K, L>
            + Check<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + Check<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + Check<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + ParseFastJsonObjectProperties<Char>,
        *const Char: CompareCharsEqualUnsigned<u8>,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
        JsonContinuation<Char>: Type,
        *const u8: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        let check = StackLimitCheck::new((*this).isolate);
        if check.has_overflowed() {
            return Self::parse_json_value::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(this);
        }
        Self::consume(this, JsonToken::LBRACE);
        // Fast-reject the common case where an object starts directly with a property
        // quote (`{"a":...}`) before calling `Check<JsonToken::RBRACE>()`, which
        // otherwise calls `get_next_non_whitespace_token()` and populates `next` even
        // though `ParseFastJsonObjectProperties` scans from `cursor` directly.
        if <Self as CurrentCharacter>::current_character(this) != b'"' as u32
            && Self::check::<{ JsonToken::RBRACE as u8 }, N, M>(this)
        {
            return MaybeHandle::from_handle::<JSObject>(Factory::new_js_object(
                Self::factory(this),
                DirectHandle::<JSFunction>::from_handle((*this).object_constructor),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        rt::scoped!(
            JsonContinuation<Char>,
            cont = JsonContinuation::<Char>::new(
                (*this).isolate,
                JsonContinuationType::ObjectProperty,
                <SmallVector<JsonProperty, 32>>::size(&raw const (*this).property_stack)
            )
        );
        let first_token_msg = MessageTemplate::JsonParseExpectedPropNameOrRBrace;
        let success: bool = if !feedback.base.is_null() {
            let descriptors = handle::<Tagged<DescriptorArray>, DescriptorArray>(
                Map::instance_descriptors(feedback.arrow().arrow()),
                (*this).isolate,
            );
            let nof_descriptors = Map::number_of_own_descriptors(feedback.arrow().arrow()) as u16;
            if nof_descriptors == 0 {
                // Empty descriptor array is technically fast iterable, but the fast
                // iteration expects at least 1 property.
                Self::parse_slow_json_object_properties::<N2_5, N2_6, K, L, N2_3, N2_4, N, M, N2, N2_2>(
                    this,
                    &raw mut cont,
                    first_token_msg,
                )
            } else {
                match DescriptorArray::fast_iterable(descriptors.arrow().arrow()) {
                    FastIterableState::JsonFast => {
                        <Self as ParseFastJsonObjectProperties<Char>>::parse_fast_json_object_properties(
                            this,
                            &raw mut cont,
                            first_token_msg,
                            descriptors,
                            nof_descriptors,
                        )
                    }
                    FastIterableState::JsonSlow => {
                        Self::parse_slow_json_object_properties::<N2_5, N2_6, K, L, N2_3, N2_4, N, M, N2, N2_2>(
                            this,
                            &raw mut cont,
                            first_token_msg,
                        )
                    }
                    FastIterableState::Unknown => {
                        Self::parse_unknown_json_object_properties::<N2_5, N2_6, K, L, N2_3, N2_4, N, M, N2, N2_2>(
                            this,
                            &raw mut cont,
                            first_token_msg,
                            descriptors,
                            nof_descriptors,
                        )
                    }
                }
            }
        } else {
            Self::parse_slow_json_object_properties::<N2_5, N2_6, K, L, N2_3, N2_4, N, M, N2, N2_2>(
                this,
                &raw mut cont,
                first_token_msg,
            )
        };
        if !success {
            return MaybeHandle::new();
        }
        if !Self::expect::<{ JsonToken::RBRACE as u8 }>(
            this,
            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedCommaOrRBrace),
        ) {
            return MaybeHandle::<Object>::new();
        }
        let result = Handle::<Object>::from_handle::<JSObject>(Self::build_json_object(
            this,
            &raw const cont,
            DirectHandle::<Map>::from_handle(feedback),
        ));
        <SmallVector<JsonProperty, 32>>::resize_2(
            &raw mut (*this).property_stack,
            JsonContinuation::<Char>::index(&raw const cont),
        );
        MaybeHandle::from_handle::<Object>(HandleScope::close_and_escape_object_handle(&raw mut cont.scope, result))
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
        this: *mut Self,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: GetTokenForCharacter,
        Self: MakeString
            + ScanJsonString
            + ParseJsonNumberAsDoubleOrSmi
            + Check<Char, { JsonToken::RBRACE as u8 }, N, M>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter
            + Check<Char, { JsonToken::COLON as u8 }, K, L>
            + Check<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + Check<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + Check<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + ParseFastJsonObjectProperties<Char>,
        *const Char: CompareCharsEqualUnsigned<u8>,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
        JsonContinuation<Char>: Type,
        *const u8: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        let check = StackLimitCheck::new((*this).isolate);
        if check.has_overflowed() {
            return Self::parse_json_value::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(this);
        }
        Self::consume(this, JsonToken::LBRACK);
        if Self::check::<{ JsonToken::RBRACK as u8 }, N2, N2_2>(this) {
            return MaybeHandle::from_handle::<JSArray>(Factory::new_js_array(
                Self::factory(this),
                0,
                ElementsKind::PACKED_SMI_ELEMENTS,
                AllocationType::Young,
            ));
        }
        rt::scoped!(HandleScope, handle_scope = HandleScope::new((*this).isolate));
        let start = SmallVectorObjectHandleAllocator128::size(&raw const (*this).element_stack);
        // Avoid allocating HeapNumbers until we really need to.
        let mut saw_double = false;
        let mut success = false;
        // get_next_non_whitespace_token was performed by Check(JsonToken::RBRACK).
        while matches!(Self::peek(this), JsonToken::NUMBER) {
            let mut current_double = 0.0f64;
            let mut current_smi: i32 = 0;
            if <Self as ParseJsonNumberAsDoubleOrSmi>::parse_json_number_as_double_or_smi(
                this,
                &raw mut current_double,
                &raw mut current_smi,
            ) {
                saw_double = true;
                <SmallVector<f64, 64>>::push_back(&raw mut (*this).double_elements, current_double);
            } else if saw_double {
                <SmallVector<f64, 64>>::push_back(&raw mut (*this).double_elements, current_smi as f64);
            } else {
                <SmallVector<i32, 64>>::push_back(&raw mut (*this).smi_elements, current_smi);
            }
            if Self::check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>(this) {
                Self::get_next_non_whitespace_token(this);
            } else {
                if !Self::expect::<{ JsonToken::RBRACK as u8 }>(
                    this,
                    optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedCommaOrRBrack),
                ) {
                    return MaybeHandle::<Object>::new();
                }
                success = true;
                break;
            }
        }
        if success {
            // We managed to parse the whole array either as Smis or doubles. Empty
            // arrays are handled above, so here we will have some elements.
            let length =
                <SmallVector<i32, 64>>::size(&raw const (*this).smi_elements)
                    .wrapping_add(<SmallVector<f64, 64>>::size(&raw const (*this).double_elements))
                    as i32;
            let array: Handle<JSArray>;
            if !saw_double {
                array = Factory::new_js_array_elements_kind(
                    Self::factory(this),
                    ElementsKind::PACKED_SMI_ELEMENTS,
                    length as u32,
                    length as u32,
                    ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
                    AllocationType::Young,
                );
                let elements = cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(
                    JSObject::elements(array.arrow().arrow() as *const JSObject),
                );
                for i in 0..length {
                    <TaggedArrayBase<FixedArray, Object>>::set(
                        elements.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i as u32,
                        Smi::from_int(*<SmallVector<i32, 64>>::index(&raw mut (*this).smi_elements, i as usize)),
                    );
                }
            } else {
                array = Factory::new_js_array_elements_kind(
                    Self::factory(this),
                    ElementsKind::PACKED_DOUBLE_ELEMENTS,
                    length as u32,
                    length as u32,
                    ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
                    AllocationType::Young,
                );
                let elements = cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                    JSObject::elements(array.arrow().arrow() as *const JSObject),
                );
                let mut i: i32 = 0;
                for element in rt::values(
                    <SmallVector<i32, 64>>::begin(&raw mut (*this).smi_elements),
                    <SmallVector<i32, 64>>::end(&raw mut (*this).smi_elements),
                ) {
                    FixedDoubleArray::set(elements.arrow(), i as u32, element as f64);
                    i = i.wrapping_add(1);
                }
                for element in rt::values(
                    <SmallVector<f64, 64>>::begin(&raw mut (*this).double_elements),
                    <SmallVector<f64, 64>>::end(&raw mut (*this).double_elements),
                ) {
                    FixedDoubleArray::set(elements.arrow(), i as u32, element);
                    i = i.wrapping_add(1);
                }
            }
            <SmallVector<i32, 64>>::resize(&raw mut (*this).smi_elements, 0);
            <SmallVector<f64, 64>>::resize(&raw mut (*this).double_elements, 0);
            return MaybeHandle::from_handle::<JSArray>(HandleScope::close_and_escape::<JSArray>(
                &raw mut handle_scope,
                array,
            ));
        }
        // Otherwise, we fell out of the while loop above because the next element
        // is not a number. Move the smi_elements and double_elements to
        // element_stack and continue parsing the next element.
        for element in rt::values(
            <SmallVector<i32, 64>>::begin(&raw mut (*this).smi_elements),
            <SmallVector<i32, 64>>::end(&raw mut (*this).smi_elements),
        ) {
            SmallVectorObjectHandleAllocator128::emplace_back_handle_move::<Smi>(
                &raw mut (*this).element_stack,
                &mut handle::<TaggedSmi, Smi>(Smi::from_int(element), (*this).isolate),
            );
        }
        <SmallVector<i32, 64>>::resize(&raw mut (*this).smi_elements, 0);
        for element in rt::values(
            <SmallVector<f64, 64>>::begin(&raw mut (*this).double_elements),
            <SmallVector<f64, 64>>::end(&raw mut (*this).double_elements),
        ) {
            SmallVectorObjectHandleAllocator128::emplace_back_handle_move::<Union<Smi, HeapNumber>>(
                &raw mut (*this).element_stack,
                &mut FactoryBase::<Factory>::new_number_young(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    element,
                ),
            );
        }
        <SmallVector<f64, 64>>::resize(&raw mut (*this).double_elements, 0);
        let mut value = Handle::<Object>::new();
        if !Self::parse_json_value_recursive::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(this, Handle::<Map>::new())
            .to_handle(&raw mut value)
        {
            return MaybeHandle::new();
        }
        SmallVectorObjectHandleAllocator128::emplace_back(&raw mut (*this).element_stack, &raw mut value);
        while Self::check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>(this) {
            let mut feedback = Handle::<Map>::new();
            if is_js_object(value.deref_object()) {
                let maybe_feedback = HeapObject::map(
                    cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(value.deref_object()).arrow()
                        as *const HeapObject,
                );
                // Don't consume feedback from objects with a map that's detached
                // from the transition tree.
                if !Map::is_detached(maybe_feedback.arrow(), (*this).isolate) {
                    feedback = handle::<Tagged<Map>, Map>(maybe_feedback, (*this).isolate);
                }
            }
            if !Self::parse_json_value_recursive::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(this, feedback)
                .to_handle(&raw mut value)
            {
                return MaybeHandle::new();
            }
            SmallVectorObjectHandleAllocator128::emplace_back(&raw mut (*this).element_stack, &raw mut value);
        }
        if !Self::expect::<{ JsonToken::RBRACK as u8 }>(
            this,
            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedCommaOrRBrack),
        ) {
            return MaybeHandle::<Object>::new();
        }
        let result = Self::build_json_array(this, start);
        SmallVectorObjectHandleAllocator128::resize_2(&raw mut (*this).element_stack, start);
        MaybeHandle::from_handle::<Object>(HandleScope::close_and_escape_object_handle(&raw mut handle_scope, result))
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
        this: *mut Self,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: GetTokenForCharacter,
        Self: MakeString
            + ScanJsonString
            + ParseJsonNumberAsDoubleOrSmi
            + Check<Char, { JsonToken::RBRACE as u8 }, N, M>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter
            + Check<Char, { JsonToken::COLON as u8 }, K, L>
            + Check<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + Check<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + Check<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>,
        *const Char: CompareCharsEqualUnsigned<u8>,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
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
        // Record the start position and end position for the primitive values.
        // Workaround for -Wunused-but-set-variable on old gcc versions (version < 8).
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::object!(element_val_node_stack = SmallVectorObjectHandleAllocator16::construct());
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::object!(property_val_node_stack = SmallVectorObjectHandleAllocator16::construct());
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

                match Self::peek(this) {
                    JsonToken::STRING => {
                        Self::consume(this, JsonToken::STRING);
                        value = Handle::<Object>::from_handle::<String>(<Self as MakeString>::make_string(
                            this,
                            &<Self as ScanJsonString>::scan_json_string(this, false),
                            Handle::<String>::new(),
                        ));
                    }
                    JsonToken::NUMBER => {
                        value = Self::parse_json_number(this);
                    }
                    JsonToken::LBRACE => 'switch: {
                        Self::consume(this, JsonToken::LBRACE);
                        if Self::check::<{ JsonToken::RBRACE as u8 }, N, M>(this) {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle::<Object>::from_handle::<JSObject>(Factory::new_js_object(
                                Self::factory(this),
                                DirectHandle::<JSFunction>::from_handle((*this).object_constructor),
                                AllocationType::Young,
                                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        JsonContinuations::<Char>::make(
                            cont,
                            JsonContinuationType::ObjectProperty,
                            <SmallVector<JsonProperty, 32>>::size(&raw const (*this).property_stack),
                        );
                        // Parse the property key.
                        // get_next_non_whitespace_token was already performed by
                        // Check(JsonToken::RBRACE).
                        if !Self::expect::<{ JsonToken::STRING as u8 }>(
                            this,
                            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedPropNameOrRBrace),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        <SmallVector<JsonProperty, 32>>::emplace_back_4::<JsonString, JsonString>(
                            &raw mut (*this).property_stack,
                            &mut Self::scan_json_property_key(this, JsonContinuations::<Char>::current(cont)),
                        );
                        if !Self::expect_next::<{ JsonToken::COLON as u8 }, K, L>(
                            this,
                            optional::<MessageTemplate>::from_v(
                                MessageTemplate::JsonParseExpectedColonAfterPropertyName,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    JsonToken::LBRACK => 'switch: {
                        Self::consume(this, JsonToken::LBRACK);
                        if Self::check::<{ JsonToken::RBRACK as u8 }, N2, N2_2>(this) {
                            value = Handle::<Object>::from_handle::<JSArray>(Factory::new_js_array(
                                Self::factory(this),
                                0,
                                ElementsKind::PACKED_SMI_ELEMENTS,
                                AllocationType::Young,
                            ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonContinuations::<Char>::make(
                            cont,
                            JsonContinuationType::ArrayElement,
                            SmallVectorObjectHandleAllocator128::size(&raw const (*this).element_stack),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    JsonToken::TRUE_LITERAL => {
                        Self::scan_literal::<5>(this, rt::literal(b"true\0"));
                        value = Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                    }
                    JsonToken::FALSE_LITERAL => {
                        Self::scan_literal::<6>(this, rt::literal(b"false\0"));
                        value = Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                    }
                    JsonToken::NULL_LITERAL => {
                        Self::scan_literal::<5>(this, rt::literal(b"null\0"));
                        value = Handle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                            Self::factory(this) as *mut FactoryBase<Factory>,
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
                match <JsonContinuation<Char> as Type>::type_(JsonContinuations::<Char>::current(cont)) {
                    JsonContinuationType::Return => {
                        return MaybeHandle::<Object>::from_handle::<Object>(
                            JsonContinuations::<Char>::close_and_escape(cont, value),
                        );
                    }
                    JsonContinuationType::ObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*<SmallVector<JsonProperty, 32>>::back(&raw mut (*this).property_stack)).value = value;
                        if Self::check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>(this) {
                            // Parse the property key.
                            if !Self::expect_next::<{ JsonToken::STRING as u8 }, N2_5, N2_6>(
                                this,
                                optional::<MessageTemplate>::from_v(
                                    MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            <SmallVector<JsonProperty, 32>>::emplace_back_4::<JsonString, JsonString>(
                                &raw mut (*this).property_stack,
                                &mut Self::scan_json_property_key(this, JsonContinuations::<Char>::current(cont)),
                            );
                            if !Self::expect_next::<{ JsonToken::COLON as u8 }, K, L>(
                                this,
                                optional::<MessageTemplate>::from_v(
                                    MessageTemplate::JsonParseExpectedColonAfterPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle::<Map>::new();
                        if JsonContinuations::<Char>::has_array_feedback(
                            cont,
                            SmallVectorObjectHandleAllocator128::size(&raw const (*this).element_stack),
                        ) && is_js_object(
                            (*SmallVectorObjectHandleAllocator128::back(&raw mut (*this).element_stack)).deref_object(),
                        ) {
                            let maybe_feedback = HeapObject::map(
                                cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(
                                    (*SmallVectorObjectHandleAllocator128::back(&raw mut (*this).element_stack))
                                        .deref_object(),
                                )
                                .arrow() as *const HeapObject,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::is_detached(maybe_feedback.arrow(), (*this).isolate) {
                                feedback = handle::<Tagged<Map>, Map>(maybe_feedback, (*this).isolate);
                            }
                        }
                        value = Handle::<Object>::from_handle::<JSObject>(Self::build_json_object(
                            this,
                            JsonContinuations::<Char>::current(cont),
                            DirectHandle::<Map>::from_handle(feedback),
                        ));
                        if !Self::expect::<{ JsonToken::RBRACE as u8 }>(
                            this,
                            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedCommaOrRBrace),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the object.
                        let start = JsonContinuation::<Char>::index(JsonContinuations::<Char>::current(cont));
                        value = JsonContinuations::<Char>::pop_and_escape(cont, value);
                        <SmallVector<JsonProperty, 32>>::resize_2(&raw mut (*this).property_stack, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    JsonContinuationType::ArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVectorObjectHandleAllocator128::emplace_back(
                            &raw mut (*this).element_stack,
                            &raw mut value,
                        );
                        // Break to start producing the subsequent element value.
                        if Self::check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>(this) {
                            break 'switch;
                        }
                        let start = JsonContinuation::<Char>::index(JsonContinuations::<Char>::current(cont));
                        value = Self::build_json_array(this, start);
                        if !Self::expect::<{ JsonToken::RBRACK as u8 }>(
                            this,
                            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedCommaOrRBrack),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the array.
                        value = JsonContinuations::<Char>::pop_and_escape(cont, value);
                        SmallVectorObjectHandleAllocator128::resize_2(&raw mut (*this).element_stack, start);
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
        this: *mut Self,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: GetTokenForCharacter,
        Self: MakeString
            + ScanJsonString
            + ParseJsonNumberAsDoubleOrSmi
            + Check<Char, { JsonToken::RBRACE as u8 }, N, M>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter
            + Check<Char, { JsonToken::COLON as u8 }, K, L>
            + Check<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + Check<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + Check<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>,
        *const Char: CompareCharsEqualUnsigned<u8>,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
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
        rt::object!(element_val_node_stack = SmallVectorObjectHandleAllocator16::construct());
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::object!(property_val_node_stack = SmallVectorObjectHandleAllocator16::construct());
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
                        value = Handle::<Object>::from_handle::<String>(<Self as MakeString>::make_string(
                            this,
                            &<Self as ScanJsonString>::scan_json_string(this, false),
                            Handle::<String>::new(),
                        ));
                        let end_position = Self::position(this);
                        val_node = Handle::<Object>::from_handle::<String>(Factory::new_sub_string_handle(
                            Isolate::factory((*this).isolate),
                            (*this).source,
                            start_position,
                            end_position,
                        ));
                    }
                    JsonToken::NUMBER => {
                        value = Self::parse_json_number(this);
                        let end_position = Self::position(this);
                        val_node = Handle::<Object>::from_handle::<String>(Factory::new_sub_string_handle(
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
                            value = Handle::<Object>::from_handle::<JSObject>(Factory::new_js_object(
                                Self::factory(this),
                                DirectHandle::<JSFunction>::from_handle((*this).object_constructor),
                                AllocationType::Young,
                                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            val_node = Handle::<Object>::from_handle::<ObjectTwoHashTable>(HashTable::<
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
                        JsonContinuations::<Char>::make(
                            cont,
                            JsonContinuationType::ObjectProperty,
                            <SmallVector<JsonProperty, 32>>::size(&raw const (*this).property_stack),
                        );
                        // Parse the property key.
                        // get_next_non_whitespace_token was already performed by
                        // Check(JsonToken::RBRACE).
                        if !Self::expect::<{ JsonToken::STRING as u8 }>(
                            this,
                            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedPropNameOrRBrace),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        <SmallVector<JsonProperty, 32>>::emplace_back_4::<JsonString, JsonString>(
                            &raw mut (*this).property_stack,
                            &mut Self::scan_json_property_key(this, JsonContinuations::<Char>::current(cont)),
                        );
                        SmallVectorObjectHandleAllocator16::emplace_back(
                            property_val_node_stack,
                            &mut Handle::<Object>::new(),
                        );
                        if !Self::expect_next::<{ JsonToken::COLON as u8 }, K, L>(
                            this,
                            optional::<MessageTemplate>::from_v(
                                MessageTemplate::JsonParseExpectedColonAfterPropertyName,
                            ),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    JsonToken::LBRACK => 'switch: {
                        Self::consume(this, JsonToken::LBRACK);
                        if Self::check::<{ JsonToken::RBRACK as u8 }, N2, N2_2>(this) {
                            value = Handle::<Object>::from_handle::<JSArray>(Factory::new_js_array(
                                Self::factory(this),
                                0,
                                ElementsKind::PACKED_SMI_ELEMENTS,
                                AllocationType::Young,
                            ));
                            val_node =
                                Handle::<Object>::from_handle::<FixedArray>(FactoryBase::<Factory>::new_fixed_array(
                                    Self::factory(this) as *mut FactoryBase<Factory>,
                                    0,
                                    AllocationType::Young,
                                    AllocationHint::new(),
                                ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonContinuations::<Char>::make(
                            cont,
                            JsonContinuationType::ArrayElement,
                            SmallVectorObjectHandleAllocator128::size(&raw const (*this).element_stack),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    JsonToken::TRUE_LITERAL => {
                        Self::scan_literal::<5>(this, rt::literal(b"true\0"));
                        value = Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                        val_node =
                            Handle::<Object>::from_handle::<InternalizedString>(FactoryBase::<Factory>::true_string::<
                                Isolate,
                            >(
                                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                            ));
                    }
                    JsonToken::FALSE_LITERAL => {
                        Self::scan_literal::<6>(this, rt::literal(b"false\0"));
                        value = Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                        val_node = Handle::<Object>::from_handle::<InternalizedString>(
                            FactoryBase::<Factory>::false_string::<Isolate>(
                                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                            ),
                        );
                    }
                    JsonToken::NULL_LITERAL => {
                        Self::scan_literal::<5>(this, rt::literal(b"null\0"));
                        value = Handle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                            Self::factory(this) as *mut FactoryBase<Factory>,
                        ));
                        val_node =
                            Handle::<Object>::from_handle::<InternalizedString>(FactoryBase::<Factory>::null_string::<
                                Isolate,
                            >(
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
                match <JsonContinuation<Char> as Type>::type_(JsonContinuations::<Char>::current(cont)) {
                    JsonContinuationType::Return => {
                        let mut t = JsonContinuations::<Char>::close_and_escape_with_val_node(cont, value, val_node);
                        TupleObjectMaybeHandleRef::assign_pair_object::<Object>(
                            &mut tie::<*mut Handle<Object>, *mut MaybeHandle<Object>>(
                                &raw mut value,
                                &raw mut (*this).parsed_val_node,
                            ),
                            &raw mut t,
                        );
                        return MaybeHandle::from_handle::<Object>(value);
                    }
                    JsonContinuationType::ObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*<SmallVector<JsonProperty, 32>>::back(&raw mut (*this).property_stack)).value = value;
                        *SmallVectorObjectHandleAllocator16::back(property_val_node_stack) = val_node;
                        if Self::check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>(this) {
                            // Parse the property key.
                            if !Self::expect_next::<{ JsonToken::STRING as u8 }, N2_5, N2_6>(
                                this,
                                optional::<MessageTemplate>::from_v(
                                    MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            <SmallVector<JsonProperty, 32>>::emplace_back_4::<JsonString, JsonString>(
                                &raw mut (*this).property_stack,
                                &mut Self::scan_json_property_key(this, JsonContinuations::<Char>::current(cont)),
                            );
                            SmallVectorObjectHandleAllocator16::emplace_back(
                                property_val_node_stack,
                                &mut Handle::<Object>::new(),
                            );
                            if !Self::expect_next::<{ JsonToken::COLON as u8 }, K, L>(
                                this,
                                optional::<MessageTemplate>::from_v(
                                    MessageTemplate::JsonParseExpectedColonAfterPropertyName,
                                ),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle::<Map>::new();
                        if JsonContinuations::<Char>::has_array_feedback(
                            cont,
                            SmallVectorObjectHandleAllocator128::size(&raw const (*this).element_stack),
                        ) && is_js_object(
                            (*SmallVectorObjectHandleAllocator128::back(&raw mut (*this).element_stack)).deref_object(),
                        ) {
                            let maybe_feedback = HeapObject::map(
                                cast::<TaggedObject, Tagged<JSObject>, JSObject, Object>(
                                    (*SmallVectorObjectHandleAllocator128::back(&raw mut (*this).element_stack))
                                        .deref_object(),
                                )
                                .arrow() as *const HeapObject,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::is_detached(maybe_feedback.arrow(), (*this).isolate) {
                                feedback = handle::<Tagged<Map>, Map>(maybe_feedback, (*this).isolate);
                            }
                        }
                        value = Handle::<Object>::from_handle::<JSObject>(
                            Self::build_json_object_should_track_json_source(
                                this,
                                JsonContinuations::<Char>::current(cont),
                                DirectHandle::<Map>::from_handle(feedback),
                            ),
                        );
                        if !Self::expect::<{ JsonToken::RBRACE as u8 }>(
                            this,
                            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedCommaOrRBrace),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the object.
                        let start = JsonContinuation::<Char>::index(JsonContinuations::<Char>::current(cont));
                        let num_properties = <SmallVector<JsonProperty, 32>>::size(&raw const (*this).property_stack)
                            .wrapping_sub(start) as i32;
                        let mut table = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::make(
                            Self::isolate(this),
                            num_properties as u32,
                            AllocationType::Young,
                            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                        );
                        for i in 0..num_properties {
                            let property = <SmallVector<JsonProperty, 32>>::index(
                                &raw mut (*this).property_stack,
                                start.wrapping_add(i as usize),
                            ) as *const JsonProperty;
                            let property_val_node =
                                DirectHandle::<Object>::from_handle(*SmallVectorObjectHandleAllocator16::index(
                                    property_val_node_stack,
                                    start.wrapping_add(i as usize),
                                ));
                            let property_snapshot = DirectHandle::<Object>::from_handle((*property).value);
                            let key: DirectHandle<String> = if (*property).string.is_index() {
                                Factory::uint32_to_string(Self::factory(this), (*property).string.index(), true)
                            } else {
                                DirectHandle::<String>::from_handle(<Self as MakeString>::make_string(
                                    this,
                                    &raw const (*property).string,
                                    Handle::<String>::new(),
                                ))
                            };
                            table = ObjectMultiHashTableBase::put(
                                Self::isolate(this),
                                table,
                                DirectHandle::<Object>::from_direct_handle(key),
                                &ArrayObjectDirectHandle2 { __elems: [property_val_node, property_snapshot] },
                            );
                        }
                        SmallVectorObjectHandleAllocator16::resize_2(property_val_node_stack, start);
                        let mut t = JsonContinuations::<Char>::pop_and_escape_with_val_node_object_two_hash_table(
                            cont, value, table,
                        );
                        TupleObjectHandleRef::assign_pair_object::<ObjectTwoHashTable>(
                            &mut tie::<*mut Handle<Object>, *mut Handle<Object>>(&raw mut value, &raw mut val_node),
                            &raw mut t,
                        );
                        <SmallVector<JsonProperty, 32>>::resize_2(&raw mut (*this).property_stack, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    JsonContinuationType::ArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVectorObjectHandleAllocator128::emplace_back(
                            &raw mut (*this).element_stack,
                            &raw mut value,
                        );
                        SmallVectorObjectHandleAllocator16::emplace_back(element_val_node_stack, &raw mut val_node);
                        // Break to start producing the subsequent element value.
                        if Self::check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>(this) {
                            break 'switch;
                        }
                        let start = JsonContinuation::<Char>::index(JsonContinuations::<Char>::current(cont));
                        value = Self::build_json_array(this, start);
                        if !Self::expect::<{ JsonToken::RBRACK as u8 }>(
                            this,
                            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedCommaOrRBrack),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the array.
                        let num_elements = SmallVectorObjectHandleAllocator128::size(&raw const (*this).element_stack)
                            .wrapping_sub(start) as i32;
                        let val_node_and_snapshot_array =
                            DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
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
                                (*SmallVectorObjectHandleAllocator16::index(
                                    element_val_node_stack,
                                    start.wrapping_add(i as usize),
                                ))
                                .deref_object(),
                                DEFAULT_MODE,
                            );
                            <TaggedArrayBase<FixedArray, Object>>::set_value(
                                raw_val_node_and_snapshot_array.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                                i.wrapping_mul(2).wrapping_add(1) as u32,
                                (*SmallVectorObjectHandleAllocator128::index(
                                    &raw mut (*this).element_stack,
                                    start.wrapping_add(i as usize),
                                ))
                                .deref_object(),
                                DEFAULT_MODE,
                            );
                        }
                        SmallVectorObjectHandleAllocator16::resize_2(element_val_node_stack, start);
                        let mut t = JsonContinuations::<Char>::pop_and_escape_with_val_node(
                            cont,
                            value,
                            val_node_and_snapshot_array,
                        );
                        TupleObjectHandleRef::assign_pair_object::<FixedArray>(
                            &mut tie::<*mut Handle<Object>, *mut Handle<Object>>(&raw mut value, &raw mut val_node),
                            &raw mut t,
                        );
                        SmallVectorObjectHandleAllocator128::resize_2(&raw mut (*this).element_stack, start);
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
    pub unsafe fn parse_json_number(this: *mut Self) -> Handle<Object>
    where
        Self: ParseJsonNumberAsDoubleOrSmi,
    {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if <Self as ParseJsonNumberAsDoubleOrSmi>::parse_json_number_as_double_or_smi(
            this,
            &raw mut double_number,
            &raw mut smi_number,
        ) {
            return Handle::from_handle::<HeapNumber>(FactoryBase::<Factory>::new_heap_number_young(
                Self::factory(this) as *mut FactoryBase<Factory>,
                double_number,
            ));
        }
        Handle::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(smi_number), (*this).isolate))
    }

    pub unsafe fn decode_string<SinkSeqString: Copy, T: Copy>(
        this: *mut Self,
        string: *const JsonString,
        intermediate: Handle<SinkSeqString>,
        hint: Handle<String>,
    ) -> Handle<String>
    where
        SinkSeqString: GetChars<T>,
        *mut T: CopyChars<Char>,
        Self: DecodeString<T>,
        *const u8: CompareCharsEqual<T>,
        *const u16: CompareCharsEqual<T>,
        Factory: InternalizeString<SinkSeqString>,
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let dest = <SinkSeqString as GetChars<T>>::get_chars(intermediate.arrow().arrow(), no_gc);
        if !(*string).has_escape() {
            <*mut T as CopyChars<Char>>::copy_chars(
                dest,
                (*this).chars.offset((*string).start() as isize),
                (*string).length() as usize,
            );
            return Handle::from_handle::<SinkSeqString>(intermediate);
        }
        <Self as DecodeString<T>>::decode_string(this, dest, (*string).start(), (*string).length());
        if !(*string).internalize() {
            return Handle::from_handle::<SinkSeqString>(intermediate);
        }
        let data = ConstVector::<T>::with_data(dest, (*string).length() as usize);
        if !hint.base.is_null() && matches_::<T>(data, DirectHandle::<String>::from_handle(hint)) {
            return hint;
        }
        <Factory as InternalizeString<SinkSeqString>>::internalize_string(Self::factory(this), intermediate)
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
        isolate: *mut Isolate,
        source: Handle<String>,
        reviver: Handle<Object>,
        script_details: optional_2<ScriptDetails, OptionalMoveBaseScriptDetails>,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Self: rt::Destroy
            + Construct
            + MakeString
            + ScanJsonString
            + ParseJsonNumberAsDoubleOrSmi
            + Check<Char, { JsonToken::RBRACE as u8 }, N, M>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter
            + Check<Char, { JsonToken::COLON as u8 }, K, L>
            + Check<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + Check<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + Check<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + ParseFastJsonObjectProperties<Char>
            + ExpectNext<Char, { JsonToken::EOS as u8 }, 0, 0>,
        Char: GetTokenForCharacter,
        *const Char: CompareCharsEqualUnsigned<u8>,
        ScanJsonPropertyKeyClosure<Char>: Call<Char, bool, 0, (), 0>,
        JsonContinuation<Char>: Type,
        *const u8: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        let _high_throughput_scope = rt::scoped(HighAllocationThroughputScope::new(V8::get_current_platform()));
        let mut collect_source_strings = is_callable(reviver.deref_object());
        if is_js_function(reviver.deref_object()) {
            let reviver_sfi = Handle::<SharedFunctionInfo>::with_object(
                JSFunction::shared(
                    cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(reviver.deref_object()).arrow(),
                ),
                isolate,
            );
            if SharedFunctionInfo::can_only_access_fixed_formal_parameters(reviver_sfi.arrow().arrow())
                && SharedFunctionInfo::internal_formal_parameter_count_without_receiver(reviver_sfi.arrow().arrow()) < 3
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
            if !Self::parse_json::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(parser, collect_source_strings)
                .to(&raw mut result)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            val_node = (*parser).parsed_val_node;
            if (*V8_FLAGS.p()).trace_json_parse_internalization.to_bool() {
                print_f(c"[JSON.parse internalization] source length=%d remaining budget for heuristic-based string internalization=%u\n".as_ptr(), rt::va!(String::length(source.arrow().arrow()), (*parser).remaining_heuristic_internalizations));
            }
        }
        if is_callable(reviver.deref_object()) {
            return JsonParseInternalizer::internalize(
                isolate,
                DirectHandle::<Object>::from_handle(result),
                reviver,
                source,
                val_node,
                collect_source_strings,
            );
        }
        MaybeHandle::from_handle::<Object>(result)
    }
}

pub const END_OF_STRING: u32 = u32::MAX;

pub const INVALID_UNICODE_CHARACTER: u32 = u32::MAX;

impl JsonParser<u8> {
    #[inline]
    pub unsafe fn current_character(this: *const Self) -> u32 {
        if Self::is_at_end(this) {
            return END_OF_STRING;
        }
        *(*this).cursor as u32
    }

    pub const MIN_ORIGINAL_SOURCE_LENGTH_FOR_CONTEXT: i32 = MAX_CONTEXT_CHARACTERS * 2 + 1;

    #[inline]
    pub unsafe fn update_pointers_callback(parser: *mut rt::c_void) {
        Self::update_pointers::<SeqOneByteString>(parser as *mut Self);
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: optional_2<ScriptDetails, OptionalMoveBaseScriptDetails>,
    ) {
        (*this).isolate = isolate;
        (*this).object_constructor = Isolate::object_function((*this).isolate);
        (*this).original_source = source;
        (*this).source = Handle::<String>::new();
        (*this).script_details = script_details;
        (*this).parsed_val_node = MaybeHandle::<Object>::new();
        SmallVectorObjectHandleAllocator128::construct_4(&raw mut (*this).element_stack);
        <SmallVector<JsonProperty, 32>>::construct_6(&raw mut (*this).property_stack);
        <SmallVector<f64, 64>>::construct_7(&raw mut (*this).double_elements);
        <SmallVector<i32, 64>>::construct_7(&raw mut (*this).smi_elements);
        (*this).remaining_heuristic_internalizations =
            (*V8_FLAGS.p()).json_parse_max_heuristically_internalized_strings.to_u32();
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
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            LocalHeap::add_gc_epilogue_callback(
                Isolate::main_thread_local_heap(isolate),
                Some(Self::update_pointers_callback),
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

    pub unsafe fn get_error_message_with_ellipses(
        this: *mut Self,
        arg: *mut DirectHandle<Object>,
        arg2: *mut DirectHandle<Object>,
        pos: i32,
    ) -> MessageTemplate {
        let mut message = MessageTemplate::None;
        let factory = Self::factory(this);
        *arg = DirectHandle::<Object>::from_handle_string(
            FactoryBase::<Factory>::lookup_single_character_string_from_code(
                factory as *mut FactoryBase<Factory>,
                *(*this).cursor as u16,
            ),
        );
        let origin_source_length = String::length((*this).original_source.arrow().arrow()) as i32;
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
            *arg2 = DirectHandle::<Object>::from_handle_string(Factory::new_sub_string_handle(
                factory,
                (*this).original_source,
                substring_start as u32,
                substring_end as u32,
            ));
        } else {
            *arg2 = DirectHandle::<Object>::from_handle_string((*this).original_source);
            // Output the entire string without ellipses but provide the token which
            // was unexpected.
            message = MessageTemplate::JsonParseUnexpectedTokenShortString;
        }
        message
    }

    /// Calculate line and column based on the current cursor position.
    /// Both values start at 1.
    pub unsafe fn calculate_file_location(
        this: *mut Self,
        line: *mut DirectHandle<Object>,
        column: *mut DirectHandle<Object>,
    ) {
        // JSON allows only \r and \n as line terminators.
        // (See https://www.json.org/json-en.html - "whitespace")
        let mut line_number: i32 = 1;
        let start = (*this).chars.offset(if is_sliced_string_heap_object((*this).original_source.deref().base) {
            SlicedString::offset(
                cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>((*this).original_source.deref())
                    .arrow(),
            )
        } else {
            0i32
        } as isize);
        let mut last_line_break = start;
        let mut cursor = start;
        let end = (*this).cursor; // cursor points to the position of the error.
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
        *line = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(line_number),
            Self::isolate(this),
        ));
        *column = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(column_number),
            Self::isolate(this),
        ));
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).chars_may_relocate {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            LocalHeap::remove_gc_epilogue_callback(
                Isolate::main_thread_local_heap(Self::isolate(this)),
                Some(Self::update_pointers_callback),
                this as *mut rt::c_void,
            );
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        <SmallVector<i32, 64>>::destroy(&raw mut (*this).smi_elements);
        <SmallVector<f64, 64>>::destroy(&raw mut (*this).double_elements);
        <SmallVector<JsonProperty, 32>>::destroy(&raw mut (*this).property_stack);
        SmallVectorObjectHandleAllocator128::destroy(&raw mut (*this).element_stack);
    }

    #[inline(always)]
    pub unsafe fn skip_whitespace(this: *mut Self, cursor: *mut LocalCursor<u8>) {
        let end = (*this).end;
        if *LocalCursor::<u8>::to_str_ref(cursor) < end && LocalCursor::<u8>::deref(cursor) <= b' ' {
            while *LocalCursor::<u8>::to_str_ref(cursor) < end
                && matches!(get_token_for_character_u8(LocalCursor::<u8>::deref(cursor)), JsonToken::WHITESPACE)
            {
                LocalCursor::<u8>::inc(cursor);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn check_with_cursor_u8(this: *mut Self, cursor: *mut LocalCursor<u8>) -> bool {
        if Self::is_next_token_2(this, *LocalCursor::<u8>::to_str_ref(cursor)) {
            return true;
        }
        Self::skip_whitespace(this, cursor);
        if Self::is_next_token_2(this, *LocalCursor::<u8>::to_str_ref(cursor)) {
            return true;
        }
        (*this).next = if *LocalCursor::<u8>::to_str_ref(cursor) < (*this).end {
            get_token_for_character_u8(LocalCursor::<u8>::deref(cursor))
        } else {
            JsonToken::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn expect_next_local_cursor_u8(
        this: *mut Self,
        cursor: *mut LocalCursor<u8>,
        error_message: optional<MessageTemplate>,
    ) -> bool {
        if Self::check_with_cursor_u8(this, cursor) {
            return true;
        }
        LocalCursor::<u8>::release(cursor);
        Self::report_unexpected_token(this, Self::peek(this), error_message);
        false
    }

    #[inline(always)]
    pub unsafe fn fast_key_match(this: *mut Self, key_chars: *const u8, key_length: u32, cursor: *const u8) -> bool {
        (key_length as usize) < rt::ptr_diff((*this).end, cursor) as usize
            && *cursor.offset(key_length as isize) == b'"'
            && compare_chars_equal::<u8, u8>(key_chars, cursor, key_length as usize)
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_string(this: *mut Self, cursor: *mut LocalCursor<u8>) -> MaybeHandle<Object> {
        let end = (*this).end;
        LocalCursor::<u8>::inc(cursor);
        if *LocalCursor::<u8>::to_str_ref(cursor) == end {
            LocalCursor::<u8>::release(cursor);
            Self::report_unexpected_token(
                this,
                JsonToken::ILLEGAL,
                optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseUnterminatedString),
            );
            return MaybeHandle::new();
        }
        if LocalCursor::<u8>::deref(cursor) == b'"' {
            LocalCursor::<u8>::inc(cursor);
            return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
        }
        // Only 1-byte single-character strings are pre-allocated in the root table;
        // 2-byte characters allocate on the heap and could GC. Unescaped control
        // characters (< 0x20) are invalid in JSON strings.
        if rt::ptr_diff(end, *LocalCursor::<u8>::to_str_ref(cursor)) >= 2
            && *(*LocalCursor::<u8>::to_str_ref(cursor)).add(1) == b'"'
            && LocalCursor::<u8>::deref(cursor) >= 0x20
            && LocalCursor::<u8>::deref(cursor) != 92
            && (size_of::<u8>() == 1 || LocalCursor::<u8>::deref(cursor) as i32 <= String::MAX_ONE_BYTE_CHAR_CODE)
        {
            let c = LocalCursor::<u8>::deref(cursor);
            LocalCursor::<u8>::add_assign(cursor, 2);
            return MaybeHandle::from_handle::<String>(
                FactoryBase::<Factory>::lookup_single_character_string_from_code(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    c as u16,
                ),
            );
        }
        let mut suspend = rt::room!(SuspendScope<u8>);
        LocalCursor::<u8>::suspend(&raw mut suspend, cursor);
        let _suspend = rt::guard(&raw mut suspend);
        let str_ = Self::scan_json_string(this, false);
        if Isolate::has_exception((*this).isolate) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle::<String>(Self::make_string(this, &raw const str_, Handle::<String>::new()))
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_property_value(
        this: *mut Self,
        cursor: *mut LocalCursor<u8>,
        key: *const JsonString,
    ) -> bool {
        if !Self::expect_next_local_cursor::<{ JsonToken::COLON as u8 }, 58, 0>(
            this,
            cursor,
            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedColonAfterPropertyName),
        ) {
            return false;
        }
        Self::skip_whitespace(this, cursor);
        if *LocalCursor::<u8>::to_str_ref(cursor) == (*this).end {
            LocalCursor::<u8>::release(cursor);
            Self::report_unexpected_token(
                this,
                JsonToken::EOS,
                optional::<MessageTemplate>::from_nullopt_t_message_template(NULLOPT),
            );
            return false;
        }
        let mut value = Handle::<Object>::new();
        match LocalCursor::<u8>::deref(cursor) {
            b'"' => {
                if !Self::parse_fast_json_string(this, cursor).to_handle(&raw mut value) {
                    return false;
                }
            }
            b'0' => 'switch: {
                if (*LocalCursor::<u8>::to_str_ref(cursor)).add(1) < (*this).end
                    && !is_json_number_continuation_u8(*(*LocalCursor::<u8>::to_str_ref(cursor)).add(1))
                {
                    LocalCursor::<u8>::inc(cursor);
                    value =
                        Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::zero(), (*this).isolate));
                    break 'switch;
                }
                let mut suspend = rt::room!(SuspendScope<u8>);
                LocalCursor::<u8>::suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                if !Self::parse_general_json_number(this, (*this).cursor).to_handle(&raw mut value) {
                    return false;
                }
            }
            b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' => 'switch: {
                let num_start = *LocalCursor::<u8>::to_str_ref(cursor);
                let mut smi_value = LocalCursor::<u8>::deref(cursor) as i32 - b'0' as i32;
                LocalCursor::<u8>::inc(cursor);
                scan_up_to8_more_decimal_digits_u8(
                    LocalCursor::<u8>::to_str_ref(cursor),
                    (*this).end,
                    &raw mut smi_value,
                );
                if *LocalCursor::<u8>::to_str_ref(cursor) < (*this).end
                    && !is_json_number_continuation_u8(LocalCursor::<u8>::deref(cursor))
                {
                    value = Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(
                        Smi::from_int(smi_value),
                        (*this).isolate,
                    ));
                    break 'switch;
                }
                let mut suspend = rt::room!(SuspendScope<u8>);
                LocalCursor::<u8>::suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                if !Self::parse_general_json_number(this, num_start).to_handle(&raw mut value) {
                    return false;
                }
            }
            b'-' => {
                let mut suspend = rt::room!(SuspendScope<u8>);
                LocalCursor::<u8>::suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                value = Self::parse_json_number(this);
                if Isolate::has_exception((*this).isolate) {
                    return false;
                }
            }
            b't' => {
                if !Self::scan_literal_local_cursor::<5>(this, cursor, rt::literal(b"true\0")) {
                    return false;
                }
                value = Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ));
            }
            b'f' => {
                if !Self::scan_literal_local_cursor::<6>(this, cursor, rt::literal(b"false\0")) {
                    return false;
                }
                value = Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                ));
            }
            b'n' => {
                if !Self::scan_literal_local_cursor::<5>(this, cursor, rt::literal(b"null\0")) {
                    return false;
                }
                value = Handle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                    Self::factory(this) as *mut FactoryBase<Factory>
                ));
            }
            b'{' => {
                let mut suspend = rt::room!(SuspendScope<u8>);
                LocalCursor::<u8>::suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                (*this).next = JsonToken::LBRACE;
                if !Self::parse_json_object::<125, 0, 58, 0, 93, 0, 44, 0, 34, 0>(this, Handle::<Map>::new())
                    .to_handle(&raw mut value)
                {
                    return false;
                }
            }
            b'[' => {
                let mut suspend = rt::room!(SuspendScope<u8>);
                LocalCursor::<u8>::suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                (*this).next = JsonToken::LBRACK;
                if !Self::parse_json_array::<125, 0, 58, 0, 93, 0, 44, 0, 34, 0>(this).to_handle(&raw mut value) {
                    return false;
                }
            }
            _ => {
                LocalCursor::<u8>::release(cursor);
                Self::report_unexpected_character(this, *(*this).cursor as u32);
                return false;
            }
        }
        <SmallVector<JsonProperty, 32>>::emplace_back_3::<*const JsonString, Handle<Object>, *mut Handle<Object>>(
            &raw mut (*this).property_stack,
            key,
            &raw mut value,
        );
        true
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_object_properties(
        this: *mut Self,
        cont: *mut JsonContinuation<u8>,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        rt::scoped!(LocalCursor<u8>, cursor = LocalCursor::<u8>::new(&raw mut (*this).cursor));
        loop {
            if !Self::expect_next_local_cursor::<{ JsonToken::STRING as u8 }, 34, 0>(
                this,
                &raw mut cursor,
                optional::<MessageTemplate>::from_v_ref(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName;
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let expected_key = cast::<Tagged<Name>, Tagged<String>, String, Name>(DescriptorArray::get_key(
                descriptors.arrow().arrow(),
                idx,
            ));
            let key_map = HeapObject::map(expected_key.arrow() as *const HeapObject);
            // Fast iterable keys are guaranteed to be 1-byte.
            let expected_chars = get_fast_key_chars((*this).isolate, expected_key, key_map, no_gc);
            let key_length = String::length(expected_key.arrow());
            let key_match =
                Self::fast_key_match(this, expected_chars, key_length, *LocalCursor::<u8>::to_str_ref(&raw mut cursor));
            if key_match {
                let key = JsonString::with_start(
                    rt::ptr_diff(*LocalCursor::<u8>::to_str_ref(&raw mut cursor), (*this).chars) as u32,
                    key_length,
                    /* needs_conversion = */ size_of::<u8>() == 2,
                    /* internalize = */ true,
                    /* has_escape = */ false,
                );
                InternalIndex::inc(&raw mut idx);
                LocalCursor::<u8>::add_assign(&raw mut cursor, key_length as isize);
                // Consume the closing double quote.
                LocalCursor::<u8>::inc(&raw mut cursor);
                if !Self::parse_fast_json_property_value(this, &raw mut cursor, &raw const key) {
                    return false;
                }
            } else {
                let mut suspend = rt::room!(SuspendScope<u8>);
                LocalCursor::<u8>::suspend(&raw mut suspend, &raw mut cursor);
                let _suspend = rt::guard(&raw mut suspend);
                let key = Self::scan_json_property_key(this, cont);
                if !key.is_index() {
                    // Feedback doesn't match. Finish processing the current property and
                    // continue in slow-path if we have more properties.
                    if !Self::parse_json_property_value::<58, 0, 125, 0, 93, 0, 44, 0, 34, 0>(this, &raw const key) {
                        return false;
                    }
                    if Self::check::<{ JsonToken::COMMA as u8 }, 44, 0>(this) {
                        return Self::parse_slow_json_object_properties::<34, 0, 58, 0, 44, 0, 125, 0, 93, 0>(
                            this,
                            cont,
                            first_token_msg,
                        );
                    }
                    return true;
                }
                if !Self::parse_json_property_value::<58, 0, 125, 0, 93, 0, 44, 0, 34, 0>(this, &raw const key) {
                    return false;
                }
            }
            if !Self::check_with_cursor::<44>(this, &raw mut cursor) {
                break;
            }
            if idx.eq(descriptors_end) {
                // Additional, unknown properties. Scan them slow.
                LocalCursor::<u8>::release(&raw mut cursor);
                return Self::parse_slow_json_object_properties::<34, 0, 58, 0, 44, 0, 125, 0, 93, 0>(
                    this,
                    cont,
                    first_token_msg,
                );
            }
        }
        if matches!((*this).next, JsonToken::RBRACE) && idx.eq(descriptors_end) {
            (*cont).fast_keys_matched = true;
        }
        true
    }

    /// Parses a number either as a double or a Smi, trying a fast 1-9 digit Smi
    /// scan first before falling back to `ParseGeneralJsonNumberAsDoubleOrSmi`.
    /// Returns true if it was a double, false if it was a Smi.
    #[inline(always)]
    pub unsafe fn parse_json_number_as_double_or_smi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
    ) -> bool {
        let mut cursor = (*this).cursor;
        let end = (*this).end;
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
                (*this).cursor = cursor;
                if negative {
                    *result_double = -0.0;
                    return true;
                }
                *result_smi = 0;
                return false;
            }
        } else if cursor < end && is_decimal_digit(*cursor as u32) {
            // Up to 9 decimal digits (1 initial digit + up to 8 more) always fit in a
            // Smi, whereas 10 digits ( up to 9,999,999,999 ) may overflow both 31-bit
            // and 32-bit Smi range.
            let mut i = *cursor as i32 - b'0' as i32;
            cursor = cursor.add(1);
            scan_up_to8_more_decimal_digits_u8(&raw mut cursor, end, &raw mut i);
            if cursor == end || !is_json_number_continuation_u8(*cursor) {
                (*this).cursor = cursor;
                *result_smi = if negative { i.wrapping_neg() } else { i };
                return false;
            }
        }
        Self::parse_general_json_number_as_double_or_smi(this, result_double, result_smi, start)
    }

    /// Parses a general JSON number starting at `start` via `fast_float` (and
    /// canonicalizes Smi-representable results such as `1e2` into `*result_smi`).
    /// Returns true if it was a double, false if it was a Smi.
    pub unsafe fn parse_general_json_number_as_double_or_smi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
        start: *const u8,
    ) -> bool {
        let end = (*this).end;
        let options = parse_options_t::<i8> { format: chars_format_::JSON, decimal_point: b'.' as i8, base: 10 };
        let res = from_chars_advanced_first::<i8>(start as *const i8, end as *const i8, result_double, options);
        if res.ec != errc_::INVALID_ARGUMENT {
            let cursor = res.ptr as *const u8;
            if cursor == end
                || ascii_alpha_to_lower(*cursor as u32) != b'e' as i32
                || !Self::reparse_json_double_for_error(this, start)
            {
                (*this).cursor = cursor;
                // The result might still be a smi even if it has a decimal part.
                return !double_to_smi_integer(*result_double, result_smi);
            }
        } else {
            Self::reparse_json_double_for_error(this, start);
        }
        *result_smi = 0;
        false
    }

    pub unsafe fn reparse_json_double_for_error(this: *mut Self, start: *const u8) -> bool {
        let mut cursor = start;
        let end = (*this).end;
        if *cursor == b'-' {
            cursor = cursor.add(1);
            if cursor == end || !is_decimal_digit(*cursor as u32) {
                (*this).cursor = cursor;
                Self::report_unexpected_token(
                    this,
                    JsonToken::ILLEGAL,
                    optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseNoNumberAfterMinusSign),
                );
                return true;
            }
        }
        if *cursor == b'0' {
            // Prefix zero is only allowed if it's the only digit before a decimal
            // point or exponent. If it's a digit, that's an octal literal which is an
            // error.
            cursor = cursor.add(1);
            if cursor < end && is_decimal_digit(*cursor as u32) {
                (*this).cursor = cursor;
                Self::report_unexpected_token(
                    this,
                    JsonToken::NUMBER,
                    optional::<MessageTemplate>::from_nullopt_t_message_template(NULLOPT),
                );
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
                (*this).cursor = cursor;
                Self::report_unexpected_token(
                    this,
                    JsonToken::ILLEGAL,
                    optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseUnterminatedFractionalNumber),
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
                (*this).cursor = cursor;
                Self::report_unexpected_token(
                    this,
                    JsonToken::ILLEGAL,
                    optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExponentPartMissingNumber),
                );
                return true;
            }
            // We only reach here if a valid number with an exponent is immediately
            // followed by another 'e'/'E' (e.g. "1e1e"). The number itself is valid;
            // return false so the outer parser rejects the trailing 'e'.
            return false;
        }
        unreachable!()
    }

    pub unsafe fn make_string(this: *mut Self, string: *const JsonString, hint: Handle<String>) -> Handle<String> {
        if (*string).length() == 0 {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
        }
        if (*string).length() == 1 {
            let mut first_char: u16 = 0;
            if !(*string).has_escape() {
                first_char = *(*this).chars.offset((*string).start() as isize) as u16;
            } else {
                Self::decode_string_ptr_u16(this, &raw mut first_char, (*string).start(), 1);
            }
            return FactoryBase::<Factory>::lookup_single_character_string_from_code(
                Self::factory(this) as *mut FactoryBase<Factory>,
                first_char,
            );
        }
        if !(*string).has_escape() {
            let mut should_internalize = (*string).internalize();
            // For non-escaped strings, try to internalize the following candidates:
            // 1. Property keys (string.internalize() is true in that case).
            // 2. Short one-byte strings. If we have a budget for heuristic,
            //    we can consider inserting them. Otherwise, at least try to reuse
            //    existing internalized strings without inserting new ones.
            let max_internalized_string_value_length: i32 = 10;
            if !should_internalize
                && size_of::<u8>() == 1
                && (*string).length() < max_internalized_string_value_length as u32
            {
                if (*this).remaining_heuristic_internalizations > 0 {
                    (*this).remaining_heuristic_internalizations =
                        (*this).remaining_heuristic_internalizations.wrapping_sub(1);
                    should_internalize = true;
                } else if (*this).chars_may_relocate {
                    rt::local!(
                        key = SeqSubStringKeyVtable::<SeqOneByteString>::construct(
                            (*this).isolate,
                            DirectHandle::<SeqOneByteString>::from_handle(cast::<
                                Handle<String>,
                                Handle<SeqOneByteString>,
                                SeqOneByteString,
                                String,
                            >((*this).source)),
                            (*string).start() as i32,
                            (*string).length() as i32
                        )
                    );
                    let mut existing =
                        StringTable::try_lookup_key::<Isolate, SeqSubStringKeyVtable<SeqOneByteString>, u8>(
                            Isolate::string_table((*this).isolate),
                            (*this).isolate,
                            key,
                        );
                    if existing.to_bool() {
                        return Handle::from_handle::<InternalizedString>(handle::<
                            Tagged<InternalizedString>,
                            InternalizedString,
                        >(
                            (*optional::<DirectHandle<InternalizedString>>::value_mut(&raw mut existing)).deref(),
                            (*this).isolate,
                        ));
                    }
                } else {
                    let chars = ConstVector::<u8>::with_data(
                        (*this).chars.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    rt::local!(
                        key =
                            SequentialStringKeyVtable::<u8>::construct(chars, HashSeed::from_isolate((*this).isolate))
                    );
                    let mut existing = StringTable::try_lookup_key::<Isolate, SequentialStringKeyVtable<u8>, ()>(
                        Isolate::string_table((*this).isolate),
                        (*this).isolate,
                        key,
                    );
                    if existing.to_bool() {
                        return Handle::from_handle::<InternalizedString>(handle::<
                            Tagged<InternalizedString>,
                            InternalizedString,
                        >(
                            (*optional::<DirectHandle<InternalizedString>>::value_mut(&raw mut existing)).deref(),
                            (*this).isolate,
                        ));
                    }
                }
            }
            if should_internalize {
                if !hint.base.is_null() {
                    let data = ConstVector::<u8>::with_data(
                        (*this).chars.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    if matches_::<u8>(data, DirectHandle::<String>::from_handle(hint)) {
                        return hint;
                    }
                }
                if (*this).chars_may_relocate {
                    return Factory::internalize_sub_string::<SeqOneByteString, u8>(
                        Self::factory(this),
                        cast::<Handle<String>, Handle<SeqOneByteString>, SeqOneByteString, String>((*this).source),
                        (*string).start(),
                        (*string).length(),
                    );
                }
                let chars = ConstVector::<u8>::with_data(
                    (*this).chars.offset((*string).start() as isize),
                    (*string).length() as usize,
                );
                return Handle::from_handle::<InternalizedString>(FactoryBase::<Factory>::internalize_string_u8::<
                    Isolate,
                >(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    chars,
                ));
            }
        }
        if if size_of::<u8>() == 1 {
            !(*string).needs_conversion() as isize
        } else {
            (*string).needs_conversion() as isize
        } != 0
        {
            let intermediate = FactoryBase::<Factory>::new_raw_one_byte_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
                (*string).length(),
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked();
            return Self::decode_string::<SeqOneByteString, u8>(this, string, intermediate, hint);
        }
        let intermediate = FactoryBase::<Factory>::new_raw_two_byte_string(
            Self::factory(this) as *mut FactoryBase<Factory>,
            (*string).length(),
            AllocationType::Young,
            AllocationHint::new(),
        )
        .to_handle_checked();
        Self::decode_string::<SeqTwoByteString, u16>(this, string, intermediate, hint)
    }

    pub unsafe fn decode_string_ptr_u8(this: *mut Self, mut sink: *mut u8, start: u32, mut length: u32) {
        let mut cursor = (*this).chars.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character
            let backslash_pos = find::<u8, i8>(cursor, cursor.offset(length as isize), &92);
            let to_copy = rt::ptr_diff(backslash_pos, cursor) as usize;
            copy_n_str::<u8>(cursor, to_copy, sink);
            length = length.wrapping_sub(to_copy as u32);
            cursor = cursor.add(to_copy);
            sink = sink.add(to_copy);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match get_escape_kind(*(CHARACTER_JSON_SCAN_FLAGS.p() as *const u8).offset(*cursor as isize)) {
                EscapeKind::Self_ => {
                    let v = sink;
                    sink = v.add(1);
                    *v = *cursor;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Backspace => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 8;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Tab => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 9;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::NewLine => {
                    let v = sink;
                    sink = v.add(1);
                    *v = b'\n';
                    length = length.wrapping_sub(1);
                }
                EscapeKind::FormFeed => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 12;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::CarriageReturn => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 13;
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
                        *v = value as u8;
                        length = length.wrapping_sub(1);
                    } else {
                        sbxcheck_ge!(length, 2);
                        let v = sink;
                        sink = v.add(1);
                        *v = Utf16::lead_surrogate(value) as u8;
                        let v_2 = sink;
                        sink = v_2.add(1);
                        *v_2 = Utf16::trail_surrogate(value) as u8;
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

    pub unsafe fn decode_string_ptr_u16(this: *mut Self, mut sink: *mut u16, start: u32, mut length: u32) {
        let mut cursor = (*this).chars.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character
            let backslash_pos = find::<u8, i8>(cursor, cursor.offset(length as isize), &92);
            let to_copy = rt::ptr_diff(backslash_pos, cursor) as usize;
            copy_n_str_usize(cursor, to_copy, sink);
            length = length.wrapping_sub(to_copy as u32);
            cursor = cursor.add(to_copy);
            sink = sink.add(to_copy);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match get_escape_kind(*(CHARACTER_JSON_SCAN_FLAGS.p() as *const u8).offset(*cursor as isize)) {
                EscapeKind::Self_ => {
                    let v = sink;
                    sink = v.add(1);
                    *v = *cursor as u16;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Backspace => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 8;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Tab => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 9;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::NewLine => {
                    let v = sink;
                    sink = v.add(1);
                    *v = b'\n' as u16;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::FormFeed => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 12;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::CarriageReturn => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 13;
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
                        *v = value as u16;
                        length = length.wrapping_sub(1);
                    } else {
                        sbxcheck_ge!(length, 2);
                        let v = sink;
                        sink = v.add(1);
                        *v = Utf16::lead_surrogate(value);
                        let v_2 = sink;
                        sink = v_2.add(1);
                        *v_2 = Utf16::trail_surrogate(value);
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
    pub unsafe fn scan_json_string(this: *mut Self, needs_internalization: bool) -> JsonString {
        let start = Self::position(this);
        let mut offset = start;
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
                'outer: while (*this).cursor.add(stride - 1) < (*this).end {
                    'next: {
                        let input = load_u::<u8, 16>(tag, (*this).cursor);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = or_mask128::<u8, 16>(
                            or_mask128::<u8, 16>(lt::<u8, 16>(input, mask_0x20), eq::<u8, 16>(input, mask_quote)),
                            eq::<u8, 16>(input, mask_backslash),
                        );
                        if all_false::<u8, 16>(tag, result) {
                            break 'next;
                        }
                        (*this).cursor = (*this).cursor.add(find_known_first_true::<u8, 16>(tag, result));
                        break 'outer;
                    }
                    (*this).cursor = (*this).cursor.add(stride);
                }
            }
            // Scalar fallback for remaining tail characters after the last full SIMD
            // block. When the SIMD loop found a match, *cursor is already a special
            // character and this immediately breaks.
            while (*this).cursor < (*this).end {
                let c = *(*this).cursor;
                if may_terminate_json_string(*(CHARACTER_JSON_SCAN_FLAGS.p() as *const u8).offset(c as isize)) {
                    break;
                }
                (*this).cursor = (*this).cursor.add(1);
            }
            if Self::is_at_end(this) {
                Self::report_unexpected_token(
                    this,
                    JsonToken::ILLEGAL,
                    optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseUnterminatedString),
                );
                break;
            }
            if *(*this).cursor == b'"' {
                let end = Self::position(this);
                Self::advance(this);
                let length = end.wrapping_sub(offset);
                let convert: bool =
                    if size_of::<u8>() == 1 { bits > Latin1::MAX_CHAR as u32 } else { bits <= Latin1::MAX_CHAR as u32 };
                return JsonString::with_start(start, length, convert, needs_internalization, has_escape);
            }
            if *(*this).cursor == 92 {
                has_escape = true;
                let c = Self::next_character(this);
                if !is_in_range_u32_i32(c, 0, Latin1::MAX_CHAR as i32) {
                    Self::report_unexpected_character(this, c);
                    break;
                }
                match get_escape_kind(*(CHARACTER_JSON_SCAN_FLAGS.p() as *const u8).offset(c as isize)) {
                    EscapeKind::Self_
                    | EscapeKind::Backspace
                    | EscapeKind::Tab
                    | EscapeKind::NewLine
                    | EscapeKind::FormFeed
                    | EscapeKind::CarriageReturn => {
                        offset = offset.wrapping_add(1);
                    }
                    EscapeKind::Unicode => {
                        let value = Self::scan_unicode_character(this);
                        if value == INVALID_UNICODE_CHARACTER {
                            Self::report_unexpected_token(
                                this,
                                JsonToken::ILLEGAL,
                                optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseBadUnicodeEscape),
                            );
                            return JsonString::new();
                        }
                        bits |= value;
                        // \uXXXX results in either 1 or 2 Utf16 characters, depending on
                        // whether the decoded value requires a surrogate pair.
                        offset = offset.wrapping_add((5 - (value > Utf16::MAX_NON_SURROGATE_CHAR_CODE) as i32) as u32);
                    }
                    EscapeKind::Illegal => {
                        Self::report_unexpected_token(
                            this,
                            JsonToken::ILLEGAL,
                            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseBadEscapedCharacter),
                        );
                        return JsonString::new();
                    }
                }
                Self::advance(this);
                continue;
            }
            Self::report_unexpected_token(
                this,
                JsonToken::ILLEGAL,
                optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseBadControlCharacter),
            );
            break;
        }
        JsonString::new()
    }
}

impl JsonParser<u16> {
    #[inline]
    pub unsafe fn current_character(this: *const Self) -> u32 {
        if Self::is_at_end(this) {
            return END_OF_STRING;
        }
        *(*this).cursor as u32
    }

    pub const MIN_ORIGINAL_SOURCE_LENGTH_FOR_CONTEXT: i32 = MAX_CONTEXT_CHARACTERS * 2 + 1;

    #[inline]
    pub unsafe fn update_pointers_callback(parser: *mut rt::c_void) {
        Self::update_pointers::<SeqTwoByteString>(parser as *mut Self);
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: optional_2<ScriptDetails, OptionalMoveBaseScriptDetails>,
    ) {
        (*this).isolate = isolate;
        (*this).object_constructor = Isolate::object_function((*this).isolate);
        (*this).original_source = source;
        (*this).source = Handle::<String>::new();
        (*this).script_details = script_details;
        (*this).parsed_val_node = MaybeHandle::<Object>::new();
        SmallVectorObjectHandleAllocator128::construct_4(&raw mut (*this).element_stack);
        <SmallVector<JsonProperty, 32>>::construct_6(&raw mut (*this).property_stack);
        <SmallVector<f64, 64>>::construct_7(&raw mut (*this).double_elements);
        <SmallVector<i32, 64>>::construct_7(&raw mut (*this).smi_elements);
        (*this).remaining_heuristic_internalizations =
            (*V8_FLAGS.p()).json_parse_max_heuristically_internalized_strings.to_u32();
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
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            LocalHeap::add_gc_epilogue_callback(
                Isolate::main_thread_local_heap(isolate),
                Some(Self::update_pointers_callback),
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

    pub unsafe fn get_error_message_with_ellipses(
        this: *mut Self,
        arg: *mut DirectHandle<Object>,
        arg2: *mut DirectHandle<Object>,
        pos: i32,
    ) -> MessageTemplate {
        let mut message = MessageTemplate::None;
        let factory = Self::factory(this);
        *arg = DirectHandle::<Object>::from_handle_string(
            FactoryBase::<Factory>::lookup_single_character_string_from_code(
                factory as *mut FactoryBase<Factory>,
                *(*this).cursor,
            ),
        );
        let origin_source_length = String::length((*this).original_source.arrow().arrow()) as i32;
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
            *arg2 = DirectHandle::<Object>::from_handle_string(Factory::new_sub_string_handle(
                factory,
                (*this).original_source,
                substring_start as u32,
                substring_end as u32,
            ));
        } else {
            *arg2 = DirectHandle::<Object>::from_handle_string((*this).original_source);
            // Output the entire string without ellipses but provide the token which
            // was unexpected.
            message = MessageTemplate::JsonParseUnexpectedTokenShortString;
        }
        message
    }

    pub unsafe fn calculate_file_location(
        this: *mut Self,
        line: *mut DirectHandle<Object>,
        column: *mut DirectHandle<Object>,
    ) {
        // JSON allows only \r and \n as line terminators.
        // (See https://www.json.org/json-en.html - "whitespace")
        let mut line_number: i32 = 1;
        let start = (*this).chars.offset(if is_sliced_string_heap_object((*this).original_source.deref().base) {
            SlicedString::offset(
                cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>((*this).original_source.deref())
                    .arrow(),
            )
        } else {
            0i32
        } as isize);
        let mut last_line_break = start;
        let mut cursor = start;
        let end = (*this).cursor; // cursor points to the position of the error.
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
        *line = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(line_number),
            Self::isolate(this),
        ));
        *column = DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(column_number),
            Self::isolate(this),
        ));
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).chars_may_relocate {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            LocalHeap::remove_gc_epilogue_callback(
                Isolate::main_thread_local_heap(Self::isolate(this)),
                Some(Self::update_pointers_callback),
                this as *mut rt::c_void,
            );
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        <SmallVector<i32, 64>>::destroy(&raw mut (*this).smi_elements);
        <SmallVector<f64, 64>>::destroy(&raw mut (*this).double_elements);
        <SmallVector<JsonProperty, 32>>::destroy(&raw mut (*this).property_stack);
        SmallVectorObjectHandleAllocator128::destroy(&raw mut (*this).element_stack);
    }

    #[inline(always)]
    pub unsafe fn skip_whitespace(this: *mut Self, cursor: *mut LocalCursor<u16>) {
        let end = (*this).end;
        if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) < end && LocalCursor::<u16>::deref(cursor) <= b' ' as u16 {
            while *LocalCursor::<u16>::to_u16_ptr_ref(cursor) < end
                && matches!(get_token_for_character_u16(LocalCursor::<u16>::deref(cursor)), JsonToken::WHITESPACE)
            {
                LocalCursor::<u16>::inc(cursor);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn check_with_cursor_u16(this: *mut Self, cursor: *mut LocalCursor<u16>) -> bool {
        if Self::is_next_token_2(this, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) {
            return true;
        }
        Self::skip_whitespace(this, cursor);
        if Self::is_next_token_2(this, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) {
            return true;
        }
        (*this).next = if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) < (*this).end {
            get_token_for_character_u16(LocalCursor::<u16>::deref(cursor))
        } else {
            JsonToken::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn expect_next_local_cursor_u16(
        this: *mut Self,
        cursor: *mut LocalCursor<u16>,
        error_message: optional<MessageTemplate>,
    ) -> bool {
        if Self::check_with_cursor_u16(this, cursor) {
            return true;
        }
        LocalCursor::<u16>::release(cursor);
        Self::report_unexpected_token(this, Self::peek(this), error_message);
        false
    }

    #[inline(always)]
    pub unsafe fn fast_key_match(this: *mut Self, key_chars: *const u8, key_length: u32, cursor: *const u16) -> bool {
        (key_length as usize) < rt::ptr_diff((*this).end, cursor) as usize
            && *cursor.offset(key_length as isize) == b'"' as u16
            && compare_chars_equal::<u8, u16>(key_chars, cursor, key_length as usize)
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_string(this: *mut Self, cursor: *mut LocalCursor<u16>) -> MaybeHandle<Object> {
        let end = (*this).end;
        LocalCursor::<u16>::inc(cursor);
        if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) == end {
            LocalCursor::<u16>::release(cursor);
            Self::report_unexpected_token(
                this,
                JsonToken::ILLEGAL,
                optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseUnterminatedString),
            );
            return MaybeHandle::new();
        }
        if LocalCursor::<u16>::deref(cursor) == b'"' as u16 {
            LocalCursor::<u16>::inc(cursor);
            return MaybeHandle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
        }
        // Only 1-byte single-character strings are pre-allocated in the root table;
        // 2-byte characters allocate on the heap and could GC. Unescaped control
        // characters (< 0x20) are invalid in JSON strings.
        if rt::ptr_diff(end, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) >= 2
            && *(*LocalCursor::<u16>::to_u16_ptr_ref(cursor)).add(1) == b'"' as u16
            && LocalCursor::<u16>::deref(cursor) >= 0x20
            && LocalCursor::<u16>::deref(cursor) != 92
            && (size_of::<u16>() == 1 || LocalCursor::<u16>::deref(cursor) as i32 <= String::MAX_ONE_BYTE_CHAR_CODE)
        {
            let c = LocalCursor::<u16>::deref(cursor);
            LocalCursor::<u16>::add_assign(cursor, 2);
            return MaybeHandle::from_handle::<String>(
                FactoryBase::<Factory>::lookup_single_character_string_from_code(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    c,
                ),
            );
        }
        let mut suspend = rt::room!(SuspendScope<u16>);
        LocalCursor::<u16>::suspend(&raw mut suspend, cursor);
        let _suspend = rt::guard(&raw mut suspend);
        let str_ = Self::scan_json_string(this, false);
        if Isolate::has_exception((*this).isolate) {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle::<String>(Self::make_string(this, &raw const str_, Handle::<String>::new()))
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_property_value(
        this: *mut Self,
        cursor: *mut LocalCursor<u16>,
        key: *const JsonString,
    ) -> bool {
        if !Self::expect_next_local_cursor::<{ JsonToken::COLON as u8 }, 0, 58>(
            this,
            cursor,
            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExpectedColonAfterPropertyName),
        ) {
            return false;
        }
        Self::skip_whitespace(this, cursor);
        if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) == (*this).end {
            LocalCursor::<u16>::release(cursor);
            Self::report_unexpected_token(
                this,
                JsonToken::EOS,
                optional::<MessageTemplate>::from_nullopt_t_message_template(NULLOPT),
            );
            return false;
        }
        let mut value = Handle::<Object>::new();
        match LocalCursor::<u16>::deref(cursor) {
            34 /* '"' */ => {
                if !Self::parse_fast_json_string(this, cursor).to_handle(&raw mut value) {
                    return false;
                }
            }
            48 /* '0' */ => 'switch: {
                if (*LocalCursor::<u16>::to_u16_ptr_ref(cursor)).add(1) < (*this).end && !is_json_number_continuation_u16(*(*LocalCursor::<u16>::to_u16_ptr_ref(cursor)).add(1)) {
                    LocalCursor::<u16>::inc(cursor);
                    value = Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::zero(), (*this).isolate));
                    break 'switch;
                }
                let mut suspend = rt::room!(SuspendScope<u16>);
                LocalCursor::<u16>::suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                if !Self::parse_general_json_number(this, (*this).cursor).to_handle(&raw mut value) {
                    return false;
                }
            }
            49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => 'switch: {
                let num_start = *LocalCursor::<u16>::to_u16_ptr_ref(cursor);
                let mut smi_value = LocalCursor::<u16>::deref(cursor) as i32 - b'0' as i32;
                LocalCursor::<u16>::inc(cursor);
                scan_up_to8_more_decimal_digits_u16(LocalCursor::<u16>::to_u16_ptr_ref(cursor), (*this).end, &raw mut smi_value);
                if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) < (*this).end && !is_json_number_continuation_u16(LocalCursor::<u16>::deref(cursor)) {
                    value = Handle::<Object>::from_handle::<Smi>(handle::<TaggedSmi, Smi>(Smi::from_int(smi_value), (*this).isolate));
                    break 'switch;
                }
                let mut suspend = rt::room!(SuspendScope<u16>);
                LocalCursor::<u16>::suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                if !Self::parse_general_json_number(this, num_start).to_handle(&raw mut value) {
                    return false;
                }
            }
            45 /* '-' */ => {
                let mut suspend = rt::room!(SuspendScope<u16>);
                LocalCursor::<u16>::suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                value = Self::parse_json_number(this);
                if Isolate::has_exception((*this).isolate) {
                    return false;
                }
            }
            116 /* 't' */ => {
                if !Self::scan_literal_local_cursor::<5>(this, cursor, rt::literal(b"true\0")) {
                    return false;
                }
                value = Handle::<Object>::from_handle::<True>(FactoryBase::<Factory>::true_value(Self::factory(this) as *mut FactoryBase<Factory>));
            }
            102 /* 'f' */ => {
                if !Self::scan_literal_local_cursor::<6>(this, cursor, rt::literal(b"false\0")) {
                    return false;
                }
                value = Handle::<Object>::from_handle::<False>(FactoryBase::<Factory>::false_value(Self::factory(this) as *mut FactoryBase<Factory>));
            }
            110 /* 'n' */ => {
                if !Self::scan_literal_local_cursor::<5>(this, cursor, rt::literal(b"null\0")) {
                    return false;
                }
                value = Handle::<Object>::from_handle::<Null>(FactoryBase::<Factory>::null_value(Self::factory(this) as *mut FactoryBase<Factory>));
            }
            123 /* '{' */ => {
                let mut suspend = rt::room!(SuspendScope<u16>);
                LocalCursor::<u16>::suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                (*this).next = JsonToken::LBRACE;
                if !Self::parse_json_object::<0, 125, 0, 58, 0, 93, 0, 44, 0, 34>(this, Handle::<Map>::new()).to_handle(&raw mut value) {
                    return false;
                }
            }
            91 /* '[' */ => {
                let mut suspend = rt::room!(SuspendScope<u16>);
                LocalCursor::<u16>::suspend(&raw mut suspend, cursor);
                let _suspend = rt::guard(&raw mut suspend);
                (*this).next = JsonToken::LBRACK;
                if !Self::parse_json_array::<0, 125, 0, 58, 0, 93, 0, 44, 0, 34>(this).to_handle(&raw mut value) {
                    return false;
                }
            }
            _ => {
                LocalCursor::<u16>::release(cursor);
                Self::report_unexpected_character(this, *(*this).cursor as u32);
                return false;
            }
        }
        <SmallVector<JsonProperty, 32>>::emplace_back_3::<*const JsonString, Handle<Object>, *mut Handle<Object>>(
            &raw mut (*this).property_stack,
            key,
            &raw mut value,
        );
        true
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_object_properties(
        this: *mut Self,
        cont: *mut JsonContinuation<u16>,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool {
        let mut idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        rt::scoped!(LocalCursor<u16>, cursor = LocalCursor::<u16>::new(&raw mut (*this).cursor));
        loop {
            if !Self::expect_next_local_cursor::<{ JsonToken::STRING as u8 }, 0, 34>(
                this,
                &raw mut cursor,
                optional::<MessageTemplate>::from_v_ref(first_token_msg),
            ) {
                return false;
            }
            first_token_msg = MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName;
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let expected_key = cast::<Tagged<Name>, Tagged<String>, String, Name>(DescriptorArray::get_key(
                descriptors.arrow().arrow(),
                idx,
            ));
            let key_map = HeapObject::map(expected_key.arrow() as *const HeapObject);
            // Fast iterable keys are guaranteed to be 1-byte.
            let expected_chars = get_fast_key_chars((*this).isolate, expected_key, key_map, no_gc);
            let key_length = String::length(expected_key.arrow());
            let key_match = Self::fast_key_match(
                this,
                expected_chars,
                key_length,
                *LocalCursor::<u16>::to_u16_ptr_ref(&raw mut cursor),
            );
            if key_match {
                let key = JsonString::with_start(
                    rt::ptr_diff(*LocalCursor::<u16>::to_u16_ptr_ref(&raw mut cursor), (*this).chars) as u32,
                    key_length,
                    /* needs_conversion = */ size_of::<u16>() == 2,
                    /* internalize = */ true,
                    /* has_escape = */ false,
                );
                InternalIndex::inc(&raw mut idx);
                LocalCursor::<u16>::add_assign(&raw mut cursor, key_length as isize);
                // Consume the closing double quote.
                LocalCursor::<u16>::inc(&raw mut cursor);
                if !Self::parse_fast_json_property_value(this, &raw mut cursor, &raw const key) {
                    return false;
                }
            } else {
                let mut suspend = rt::room!(SuspendScope<u16>);
                LocalCursor::<u16>::suspend(&raw mut suspend, &raw mut cursor);
                let _suspend = rt::guard(&raw mut suspend);
                let key = Self::scan_json_property_key(this, cont);
                if !key.is_index() {
                    // Feedback doesn't match. Finish processing the current property and
                    // continue in slow-path if we have more properties.
                    if !Self::parse_json_property_value::<0, 58, 0, 125, 0, 93, 0, 44, 0, 34>(this, &raw const key) {
                        return false;
                    }
                    if Self::check::<{ JsonToken::COMMA as u8 }, 0, 44>(this) {
                        return Self::parse_slow_json_object_properties::<0, 34, 0, 58, 0, 44, 0, 125, 0, 93>(
                            this,
                            cont,
                            first_token_msg,
                        );
                    }
                    return true;
                }
                if !Self::parse_json_property_value::<0, 58, 0, 125, 0, 93, 0, 44, 0, 34>(this, &raw const key) {
                    return false;
                }
            }
            if !Self::check_with_cursor_u16_local_cursor_ref::<44>(this, &raw mut cursor) {
                break;
            }
            if idx.eq(descriptors_end) {
                // Additional, unknown properties. Scan them slow.
                LocalCursor::<u16>::release(&raw mut cursor);
                return Self::parse_slow_json_object_properties::<0, 34, 0, 58, 0, 44, 0, 125, 0, 93>(
                    this,
                    cont,
                    first_token_msg,
                );
            }
        }
        if matches!((*this).next, JsonToken::RBRACE) && idx.eq(descriptors_end) {
            (*cont).fast_keys_matched = true;
        }
        true
    }

    #[inline(always)]
    pub unsafe fn parse_json_number_as_double_or_smi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
    ) -> bool {
        let mut cursor = (*this).cursor;
        let end = (*this).end;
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
                (*this).cursor = cursor;
                if negative {
                    *result_double = -0.0;
                    return true;
                }
                *result_smi = 0;
                return false;
            }
        } else if cursor < end && is_decimal_digit(*cursor as u32) {
            // Up to 9 decimal digits (1 initial digit + up to 8 more) always fit in a
            // Smi, whereas 10 digits ( up to 9,999,999,999 ) may overflow both 31-bit
            // and 32-bit Smi range.
            let mut i = *cursor as i32 - b'0' as i32;
            cursor = cursor.add(1);
            scan_up_to8_more_decimal_digits_u16(&raw mut cursor, end, &raw mut i);
            if cursor == end || !is_json_number_continuation_u16(*cursor) {
                (*this).cursor = cursor;
                *result_smi = if negative { i.wrapping_neg() } else { i };
                return false;
            }
        }
        Self::parse_general_json_number_as_double_or_smi(this, result_double, result_smi, start)
    }

    pub unsafe fn parse_general_json_number_as_double_or_smi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
        start: *const u16,
    ) -> bool {
        let end = (*this).end;
        let options = parse_options_t::<u16> { format: chars_format_::JSON, decimal_point: b'.' as u16, base: 10 };
        let res = from_chars_advanced_first::<u16>(start, end, result_double, options);
        if res.ec != errc_::INVALID_ARGUMENT {
            let cursor = res.ptr;
            if cursor == end
                || ascii_alpha_to_lower(*cursor as u32) != b'e' as i32
                || !Self::reparse_json_double_for_error(this, start)
            {
                (*this).cursor = cursor;
                // The result might still be a smi even if it has a decimal part.
                return !double_to_smi_integer(*result_double, result_smi);
            }
        } else {
            Self::reparse_json_double_for_error(this, start);
        }
        *result_smi = 0;
        false
    }

    pub unsafe fn reparse_json_double_for_error(this: *mut Self, start: *const u16) -> bool {
        let mut cursor = start;
        let end = (*this).end;
        if *cursor == b'-' as u16 {
            cursor = cursor.add(1);
            if cursor == end || !is_decimal_digit(*cursor as u32) {
                (*this).cursor = cursor;
                Self::report_unexpected_token(
                    this,
                    JsonToken::ILLEGAL,
                    optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseNoNumberAfterMinusSign),
                );
                return true;
            }
        }
        if *cursor == b'0' as u16 {
            // Prefix zero is only allowed if it's the only digit before a decimal
            // point or exponent. If it's a digit, that's an octal literal which is an
            // error.
            cursor = cursor.add(1);
            if cursor < end && is_decimal_digit(*cursor as u32) {
                (*this).cursor = cursor;
                Self::report_unexpected_token(
                    this,
                    JsonToken::NUMBER,
                    optional::<MessageTemplate>::from_nullopt_t_message_template(NULLOPT),
                );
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
                (*this).cursor = cursor;
                Self::report_unexpected_token(
                    this,
                    JsonToken::ILLEGAL,
                    optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseUnterminatedFractionalNumber),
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
                (*this).cursor = cursor;
                Self::report_unexpected_token(
                    this,
                    JsonToken::ILLEGAL,
                    optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseExponentPartMissingNumber),
                );
                return true;
            }
            // We only reach here if a valid number with an exponent is immediately
            // followed by another 'e'/'E' (e.g. "1e1e"). The number itself is valid;
            // return false so the outer parser rejects the trailing 'e'.
            return false;
        }
        unreachable!()
    }

    pub unsafe fn make_string(this: *mut Self, string: *const JsonString, hint: Handle<String>) -> Handle<String> {
        if (*string).length() == 0 {
            return Handle::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
        }
        if (*string).length() == 1 {
            let mut first_char: u16 = 0;
            if !(*string).has_escape() {
                first_char = *(*this).chars.offset((*string).start() as isize);
            } else {
                Self::decode_string_ptr_u16(this, &raw mut first_char, (*string).start(), 1);
            }
            return FactoryBase::<Factory>::lookup_single_character_string_from_code(
                Self::factory(this) as *mut FactoryBase<Factory>,
                first_char,
            );
        }
        if !(*string).has_escape() {
            let mut should_internalize = (*string).internalize();
            // For non-escaped strings, try to internalize the following candidates:
            // 1. Property keys (string.internalize() is true in that case).
            // 2. Short one-byte strings. If we have a budget for heuristic,
            //    we can consider inserting them. Otherwise, at least try to reuse
            //    existing internalized strings without inserting new ones.
            let max_internalized_string_value_length: i32 = 10;
            if !should_internalize
                && size_of::<u16>() == 1
                && (*string).length() < max_internalized_string_value_length as u32
            {
                if (*this).remaining_heuristic_internalizations > 0 {
                    (*this).remaining_heuristic_internalizations =
                        (*this).remaining_heuristic_internalizations.wrapping_sub(1);
                    should_internalize = true;
                } else if (*this).chars_may_relocate {
                    rt::local!(
                        key = SeqSubStringKeyVtable::<SeqOneByteString>::construct(
                            (*this).isolate,
                            DirectHandle::<SeqOneByteString>::from_handle(cast::<
                                Handle<String>,
                                Handle<SeqOneByteString>,
                                SeqOneByteString,
                                String,
                            >((*this).source)),
                            (*string).start() as i32,
                            (*string).length() as i32
                        )
                    );
                    let mut existing =
                        StringTable::try_lookup_key::<Isolate, SeqSubStringKeyVtable<SeqOneByteString>, u8>(
                            Isolate::string_table((*this).isolate),
                            (*this).isolate,
                            key,
                        );
                    if existing.to_bool() {
                        return Handle::from_handle::<InternalizedString>(handle::<
                            Tagged<InternalizedString>,
                            InternalizedString,
                        >(
                            (*optional::<DirectHandle<InternalizedString>>::value_mut(&raw mut existing)).deref(),
                            (*this).isolate,
                        ));
                    }
                } else {
                    let chars = ConstVector::<u16>::with_data(
                        (*this).chars.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    rt::local!(
                        key =
                            SequentialStringKeyVtable::<u16>::construct(chars, HashSeed::from_isolate((*this).isolate))
                    );
                    let mut existing = StringTable::try_lookup_key::<Isolate, SequentialStringKeyVtable<u16>, ()>(
                        Isolate::string_table((*this).isolate),
                        (*this).isolate,
                        key,
                    );
                    if existing.to_bool() {
                        return Handle::from_handle::<InternalizedString>(handle::<
                            Tagged<InternalizedString>,
                            InternalizedString,
                        >(
                            (*optional::<DirectHandle<InternalizedString>>::value_mut(&raw mut existing)).deref(),
                            (*this).isolate,
                        ));
                    }
                }
            }
            if should_internalize {
                if !hint.base.is_null() {
                    let data = ConstVector::<u16>::with_data(
                        (*this).chars.offset((*string).start() as isize),
                        (*string).length() as usize,
                    );
                    if matches_::<u16>(data, DirectHandle::<String>::from_handle(hint)) {
                        return hint;
                    }
                }
                if (*this).chars_may_relocate {
                    return Factory::internalize_sub_string::<SeqTwoByteString, u16>(
                        Self::factory(this),
                        cast::<Handle<String>, Handle<SeqTwoByteString>, SeqTwoByteString, String>((*this).source),
                        (*string).start(),
                        (*string).length(),
                    );
                }
                let chars = ConstVector::<u16>::with_data(
                    (*this).chars.offset((*string).start() as isize),
                    (*string).length() as usize,
                );
                return Handle::from_handle::<InternalizedString>(FactoryBase::<Factory>::internalize_string_u16::<
                    Isolate,
                >(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    chars,
                ));
            }
        }
        if if size_of::<u16>() == 1 {
            !(*string).needs_conversion() as isize
        } else {
            (*string).needs_conversion() as isize
        } != 0
        {
            let intermediate = FactoryBase::<Factory>::new_raw_one_byte_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
                (*string).length(),
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked();
            return Self::decode_string::<SeqOneByteString, u8>(this, string, intermediate, hint);
        }
        let intermediate = FactoryBase::<Factory>::new_raw_two_byte_string(
            Self::factory(this) as *mut FactoryBase<Factory>,
            (*string).length(),
            AllocationType::Young,
            AllocationHint::new(),
        )
        .to_handle_checked();
        Self::decode_string::<SeqTwoByteString, u16>(this, string, intermediate, hint)
    }

    pub unsafe fn decode_string_ptr_u8(this: *mut Self, mut sink: *mut u8, start: u32, mut length: u32) {
        let mut cursor = (*this).chars.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character
            let backslash_pos = find::<u16, i8>(cursor, cursor.offset(length as isize), &92);
            let to_copy = rt::ptr_diff(backslash_pos, cursor) as usize;
            copy_n_u16(cursor, to_copy, sink);
            length = length.wrapping_sub(to_copy as u32);
            cursor = cursor.add(to_copy);
            sink = sink.add(to_copy);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match get_escape_kind(*(CHARACTER_JSON_SCAN_FLAGS.p() as *const u8).offset(*cursor as isize)) {
                EscapeKind::Self_ => {
                    let v = sink;
                    sink = v.add(1);
                    *v = *cursor as u8;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Backspace => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 8;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Tab => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 9;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::NewLine => {
                    let v = sink;
                    sink = v.add(1);
                    *v = b'\n';
                    length = length.wrapping_sub(1);
                }
                EscapeKind::FormFeed => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 12;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::CarriageReturn => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 13;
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
                        *v = value as u8;
                        length = length.wrapping_sub(1);
                    } else {
                        sbxcheck_ge!(length, 2);
                        let v = sink;
                        sink = v.add(1);
                        *v = Utf16::lead_surrogate(value) as u8;
                        let v_2 = sink;
                        sink = v_2.add(1);
                        *v_2 = Utf16::trail_surrogate(value) as u8;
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

    pub unsafe fn decode_string_ptr_u16(this: *mut Self, mut sink: *mut u16, start: u32, mut length: u32) {
        let mut cursor = (*this).chars.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character
            let backslash_pos = find::<u16, i8>(cursor, cursor.offset(length as isize), &92);
            let to_copy = rt::ptr_diff(backslash_pos, cursor) as usize;
            copy_n_ptr::<*const u16, u16, *const u16>(cursor, to_copy, sink);
            length = length.wrapping_sub(to_copy as u32);
            cursor = cursor.add(to_copy);
            sink = sink.add(to_copy);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match get_escape_kind(*(CHARACTER_JSON_SCAN_FLAGS.p() as *const u8).offset(*cursor as isize)) {
                EscapeKind::Self_ => {
                    let v = sink;
                    sink = v.add(1);
                    *v = *cursor;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Backspace => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 8;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Tab => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 9;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::NewLine => {
                    let v = sink;
                    sink = v.add(1);
                    *v = b'\n' as u16;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::FormFeed => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 12;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::CarriageReturn => {
                    let v = sink;
                    sink = v.add(1);
                    *v = 13;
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
                        *v = value as u16;
                        length = length.wrapping_sub(1);
                    } else {
                        sbxcheck_ge!(length, 2);
                        let v = sink;
                        sink = v.add(1);
                        *v = Utf16::lead_surrogate(value);
                        let v_2 = sink;
                        sink = v_2.add(1);
                        *v_2 = Utf16::trail_surrogate(value);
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

    pub unsafe fn scan_json_string(this: *mut Self, needs_internalization: bool) -> JsonString {
        let start = Self::position(this);
        let mut offset = start;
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
                'outer: while (*this).cursor.add(stride - 1) < (*this).end {
                    'next: {
                        let input = load_u::<u16, 8>(tag, (*this).cursor);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = or_mask128::<u16, 8>(
                            or_mask128::<u16, 8>(lt::<u16, 8>(input, mask_0x20), eq::<u16, 8>(input, mask_quote)),
                            or_mask128::<u16, 8>(eq::<u16, 8>(input, mask_backslash), gt(input, mask_0xff)),
                        );
                        if all_false::<u16, 8>(tag, result) {
                            break 'next;
                        }
                        (*this).cursor = (*this).cursor.add(find_known_first_true::<u16, 8>(tag, result));
                        break 'outer;
                    }
                    (*this).cursor = (*this).cursor.add(stride);
                }
                if (*this).cursor < (*this).end && *(*this).cursor > Latin1::MAX_CHAR {
                    bits |= *(*this).cursor as u32;
                    (*this).cursor = (*this).cursor.add(1);
                }
            }
            // For one-byte strings, or two-byte strings already known to contain a
            // non-Latin1 character (bits > 0xff), scan for '"', '\', or control chars.
            if size_of::<u16>() == 1 || bits > Latin1::MAX_CHAR as u32 {
                'outer: while (*this).cursor.add(stride - 1) < (*this).end {
                    'next: {
                        let input = load_u::<u16, 8>(tag, (*this).cursor);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = or_mask128::<u16, 8>(
                            or_mask128::<u16, 8>(lt::<u16, 8>(input, mask_0x20), eq::<u16, 8>(input, mask_quote)),
                            eq::<u16, 8>(input, mask_backslash),
                        );
                        if all_false::<u16, 8>(tag, result) {
                            break 'next;
                        }
                        (*this).cursor = (*this).cursor.add(find_known_first_true::<u16, 8>(tag, result));
                        break 'outer;
                    }
                    (*this).cursor = (*this).cursor.add(stride);
                }
            }
            // Scalar fallback for remaining tail characters after the last full SIMD
            // block. When the SIMD loop found a match, *cursor is already a special
            // character and this immediately breaks.
            'outer: while (*this).cursor < (*this).end {
                'next: {
                    let c = *(*this).cursor;
                    if c > Latin1::MAX_CHAR {
                        bits |= c as u32;
                        break 'next;
                    }
                    if may_terminate_json_string(*(CHARACTER_JSON_SCAN_FLAGS.p() as *const u8).offset(c as isize)) {
                        break 'outer;
                    }
                }
                (*this).cursor = (*this).cursor.add(1);
            }
            if Self::is_at_end(this) {
                Self::report_unexpected_token(
                    this,
                    JsonToken::ILLEGAL,
                    optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseUnterminatedString),
                );
                break;
            }
            if *(*this).cursor == b'"' as u16 {
                let end = Self::position(this);
                Self::advance(this);
                let length = end.wrapping_sub(offset);
                let convert: bool = if size_of::<u16>() == 1 {
                    bits > Latin1::MAX_CHAR as u32
                } else {
                    bits <= Latin1::MAX_CHAR as u32
                };
                return JsonString::with_start(start, length, convert, needs_internalization, has_escape);
            }
            if *(*this).cursor == 92 {
                has_escape = true;
                let c = Self::next_character(this);
                if !is_in_range_u32_i32(c, 0, Latin1::MAX_CHAR as i32) {
                    Self::report_unexpected_character(this, c);
                    break;
                }
                match get_escape_kind(*(CHARACTER_JSON_SCAN_FLAGS.p() as *const u8).offset(c as isize)) {
                    EscapeKind::Self_
                    | EscapeKind::Backspace
                    | EscapeKind::Tab
                    | EscapeKind::NewLine
                    | EscapeKind::FormFeed
                    | EscapeKind::CarriageReturn => {
                        offset = offset.wrapping_add(1);
                    }
                    EscapeKind::Unicode => {
                        let value = Self::scan_unicode_character(this);
                        if value == INVALID_UNICODE_CHARACTER {
                            Self::report_unexpected_token(
                                this,
                                JsonToken::ILLEGAL,
                                optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseBadUnicodeEscape),
                            );
                            return JsonString::new();
                        }
                        bits |= value;
                        // \uXXXX results in either 1 or 2 Utf16 characters, depending on
                        // whether the decoded value requires a surrogate pair.
                        offset = offset.wrapping_add((5 - (value > Utf16::MAX_NON_SURROGATE_CHAR_CODE) as i32) as u32);
                    }
                    EscapeKind::Illegal => {
                        Self::report_unexpected_token(
                            this,
                            JsonToken::ILLEGAL,
                            optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseBadEscapedCharacter),
                        );
                        return JsonString::new();
                    }
                }
                Self::advance(this);
                continue;
            }
            Self::report_unexpected_token(
                this,
                JsonToken::ILLEGAL,
                optional::<MessageTemplate>::from_v(MessageTemplate::JsonParseBadControlCharacter),
            );
            break;
        }
        JsonString::new()
    }
}

impl JsonParser<u8> {
    #[inline(always)]
    pub unsafe fn is_next_token<const N: u8>(this: *const Self, cursor: *const u8) -> bool {
        let expected_char: u8 = N;
        cursor < (*this).end && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn scan_literal_local_cursor<const N: usize>(
        this: *mut Self,
        cursor: *mut LocalCursor<u8>,
        s: *const [i8; N],
    ) -> bool {
        // There's at least 1 character, we always consume a character and compare
        // the next character. The first character was compared before we jumped
        // to ScanLiteral.
        let remaining = rt::ptr_diff((*this).end, *LocalCursor::<u8>::to_str_ref(cursor)) as usize;
        if remaining >= N - 1
            && compare_chars_equal_i8_2::<u8>(
                (s as *const i8).add(1),
                (*LocalCursor::<u8>::to_str_ref(cursor)).add(1),
                N - 2,
            )
        {
            LocalCursor::<u8>::add_assign(cursor, (N - 1) as isize);
            return true;
        }
        LocalCursor::<u8>::post_inc(cursor, 0);
        let mut i: usize = 0;
        while i < (N - 2).min(remaining.wrapping_sub(1)) {
            if *(s as *const i8).add(1).add(i) as i32 != LocalCursor::<u8>::deref(cursor) as i32 {
                LocalCursor::<u8>::release(cursor);
                Self::report_unexpected_character(this, *(*this).cursor as u32);
                return false;
            }
            LocalCursor::<u8>::post_inc(cursor, 0);
            i += 1;
        }
        LocalCursor::<u8>::release(cursor);
        Self::report_unexpected_token(
            this,
            JsonToken::EOS,
            optional::<MessageTemplate>::from_nullopt_t_message_template(NULLOPT),
        );
        false
    }

    #[inline(always)]
    pub unsafe fn check_with_cursor<const N: u8>(this: *mut Self, cursor: *mut LocalCursor<u8>) -> bool {
        if Self::is_next_token::<N>(this, *LocalCursor::<u8>::to_str_ref(cursor)) {
            LocalCursor::<u8>::inc(cursor);
            return true;
        }
        JsonParser::<u8>::skip_whitespace(this, cursor);
        if Self::is_next_token::<N>(this, *LocalCursor::<u8>::to_str_ref(cursor)) {
            LocalCursor::<u8>::inc(cursor);
            return true;
        }
        (*this).next = if *LocalCursor::<u8>::to_str_ref(cursor) < (*this).end {
            get_token_for_character_u8(LocalCursor::<u8>::deref(cursor))
        } else {
            JsonToken::EOS
        };
        false
    }
}

impl JsonParser<u16> {
    #[inline(always)]
    pub unsafe fn is_next_token_u16<const N: u16>(this: *const Self, cursor: *const u16) -> bool {
        let expected_char: u16 = N;
        cursor < (*this).end && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn scan_literal_local_cursor<const N: usize>(
        this: *mut Self,
        cursor: *mut LocalCursor<u16>,
        s: *const [i8; N],
    ) -> bool {
        // There's at least 1 character, we always consume a character and compare
        // the next character. The first character was compared before we jumped
        // to ScanLiteral.
        let remaining = rt::ptr_diff((*this).end, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) as usize;
        if remaining >= N - 1
            && compare_chars_equal_i8_2::<u16>(
                (s as *const i8).add(1),
                (*LocalCursor::<u16>::to_u16_ptr_ref(cursor)).add(1),
                N - 2,
            )
        {
            LocalCursor::<u16>::add_assign(cursor, (N - 1) as isize);
            return true;
        }
        LocalCursor::<u16>::post_inc(cursor, 0);
        let mut i: usize = 0;
        while i < (N - 2).min(remaining.wrapping_sub(1)) {
            if *(s as *const i8).add(1).add(i) as i32 != LocalCursor::<u16>::deref(cursor) as i32 {
                LocalCursor::<u16>::release(cursor);
                Self::report_unexpected_character(this, *(*this).cursor as u32);
                return false;
            }
            LocalCursor::<u16>::post_inc(cursor, 0);
            i += 1;
        }
        LocalCursor::<u16>::release(cursor);
        Self::report_unexpected_token(
            this,
            JsonToken::EOS,
            optional::<MessageTemplate>::from_nullopt_t_message_template(NULLOPT),
        );
        false
    }

    #[inline(always)]
    pub unsafe fn check_with_cursor_u16_local_cursor_ref<const N: u16>(
        this: *mut Self,
        cursor: *mut LocalCursor<u16>,
    ) -> bool {
        if Self::is_next_token_u16::<N>(this, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) {
            LocalCursor::<u16>::inc(cursor);
            return true;
        }
        JsonParser::<u16>::skip_whitespace(this, cursor);
        if Self::is_next_token_u16::<N>(this, *LocalCursor::<u16>::to_u16_ptr_ref(cursor)) {
            LocalCursor::<u16>::inc(cursor);
            return true;
        }
        (*this).next = if *LocalCursor::<u16>::to_u16_ptr_ref(cursor) < (*this).end {
            get_token_for_character_u16(LocalCursor::<u16>::deref(cursor))
        } else {
            JsonToken::EOS
        };
        false
    }
}

pub const MAX_CONTEXT_CHARACTERS: i32 = 10;

impl rt::Destroy for JsonParser<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser<u8>) { JsonParser::<u8>::destroy(this) }
}

impl rt::Destroy for JsonParser<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser<u16>) { JsonParser::<u16>::destroy(this) }
}

impl<Char: Copy> modules_fuzztest::New<*mut JsonContinuation<Char>, false, (), (), (), false>
    for JsonContinuation<Char>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { JsonContinuation::<Char>::new_move(p1) }
}

impl<Char: Copy> Destroy<(), (), (), 0, 0, 0> for JsonContinuation<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { JsonContinuation::<Char>::destroy(this) }
}

pub trait Type: Sized {
    unsafe fn type_(this: *const Self) -> JsonContinuationType;
}

impl Type for JsonContinuation<u8> {
    #[inline(always)]
    unsafe fn type_(this: *const Self) -> JsonContinuationType { JsonContinuation::<u8>::type_(this) }
}

impl Type for JsonContinuation<u16> {
    #[inline(always)]
    unsafe fn type_(this: *const Self) -> JsonContinuationType { JsonContinuation::<u16>::type_(this) }
}

pub trait CurrentCharacter: Sized {
    unsafe fn current_character(this: *const Self) -> u32;
}

impl CurrentCharacter for JsonParser<u8> {
    #[inline(always)]
    unsafe fn current_character(this: *const Self) -> u32 { JsonParser::<u8>::current_character(this) }
}

impl CurrentCharacter for JsonParser<u16> {
    #[inline(always)]
    unsafe fn current_character(this: *const Self) -> u32 { JsonParser::<u16>::current_character(this) }
}

pub trait ScanLiteral<Char, const N: usize>: Sized {
    unsafe fn scan_literal(this: *mut Self, cursor: *mut LocalCursor<Char>, s: *const [i8; N]) -> bool;
}

impl<const N: usize> ScanLiteral<u8, N> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn scan_literal(this: *mut Self, cursor: *mut LocalCursor<u8>, s: *const [i8; N]) -> bool {
        JsonParser::<u8>::scan_literal_local_cursor::<N>(this, cursor, s)
    }
}

impl<const N: usize> ScanLiteral<u16, N> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn scan_literal(this: *mut Self, cursor: *mut LocalCursor<u16>, s: *const [i8; N]) -> bool {
        JsonParser::<u16>::scan_literal_local_cursor::<N>(this, cursor, s)
    }
}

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
    pub const fn escape_kind(number: u8) -> Self {
        if !matches!(number, 0..=7) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn may_terminate_json_string(flags: u8) -> bool {
    BitFieldBool3U8::decode_u8::<{ BitFieldBool3U8::MASK_BOOL }>(flags)
}

#[inline]
pub unsafe fn get_escape_kind(flags: u8) -> EscapeKind { BitFieldEscapeKind::decode_escape_kind(flags) }

#[inline]
pub unsafe fn is_number_continuation(flags: u8) -> bool {
    BitFieldBool4U8::decode_u8::<{ BitFieldBool4U8::MASK_BOOL }>(flags)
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
    is_number_continuation(*(CHARACTER_JSON_SCAN_FLAGS.p() as *const u8).offset(c as isize))
}

#[inline]
pub unsafe fn is_json_number_continuation_u16(c: u16) -> bool {
    if c > Latin1::MAX_CHAR {
        return false;
    }
    is_number_continuation(*(CHARACTER_JSON_SCAN_FLAGS.p() as *const u8).offset(c as isize))
}

#[inline(always)]
pub unsafe fn scan_up_to8_more_decimal_digits_u8(cursor: *mut *const u8, end: *const u8, smi_value: *mut i32) {
    if rt::ptr_diff(end, *cursor) >= 8 {
        let mut digits = read4_to_u32(*cursor as *const i8);
        if is_made_of_four_digits_fast(digits) {
            *smi_value = (*smi_value).wrapping_mul(10000).wrapping_add(parse_four_digits_unrolled(digits) as i32);
            *cursor = (*cursor).add(4);
            digits = read4_to_u32(*cursor as *const i8);
            if is_made_of_four_digits_fast(digits) {
                *smi_value = (*smi_value).wrapping_mul(10000).wrapping_add(parse_four_digits_unrolled(digits) as i32);
                *cursor = (*cursor).add(4);
                return;
            }
        }
        for _ in 0..3i32 {
            if !is_decimal_digit(**cursor as u32) {
                break;
            }
            *smi_value = (*smi_value).wrapping_mul(10).wrapping_add(**cursor as i32 - b'0' as i32);
            *cursor = (*cursor).add(1);
        }
    } else {
        while *cursor < end && is_decimal_digit(**cursor as u32) {
            *smi_value = (*smi_value).wrapping_mul(10).wrapping_add(**cursor as i32 - b'0' as i32);
            *cursor = (*cursor).add(1);
        }
    }
}

#[inline(always)]
pub unsafe fn scan_up_to8_more_decimal_digits_u16(cursor: *mut *const u16, end: *const u16, smi_value: *mut i32) {
    if rt::ptr_diff(end, *cursor) >= 8 {
        for _ in 0..8i32 {
            if !is_decimal_digit(**cursor as u32) {
                break;
            }
            *smi_value = (*smi_value).wrapping_mul(10).wrapping_add(**cursor as i32 - b'0' as i32);
            *cursor = (*cursor).add(1);
        }
    } else {
        while *cursor < end && is_decimal_digit(**cursor as u32) {
            *smi_value = (*smi_value).wrapping_mul(10).wrapping_add(**cursor as i32 - b'0' as i32);
            *cursor = (*cursor).add(1);
        }
    }
}

impl JsonParseInternalizer {
    pub unsafe fn internalize(
        isolate: *mut Isolate,
        result: DirectHandle<Object>,
        reviver: Handle<Object>,
        source: Handle<String>,
        val_node: MaybeHandle<Object>,
        pass_context_argument: bool,
    ) -> MaybeHandle<Object> {
        let mut internalizer =
            Self::new(isolate, cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(reviver), source);
        let holder = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let name = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        JSObject::add_property(isolate, holder, DirectHandle::<Name>::from_direct_handle(name), result, NONE);
        if pass_context_argument {
            // Three-argument reviver, so we add a context argument to each
            // callback to the reviver, and that context object will normally
            // have a source property.
            Self::internalize_json_property::<{ ReviverMode::WithSource as u32 }, { ReviverMode::WithoutSource as u32 }>(
                &raw mut internalizer,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(holder),
                name,
                val_node,
                result,
            )
        } else {
            // Faster two-argument reviver.
            Self::internalize_json_property::<
                { ReviverMode::WithoutContext as u32 },
                { ReviverMode::WithoutContext as u32 },
            >(
                &raw mut internalizer,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(holder),
                name,
                val_node,
                DirectHandle::<Object>::new(),
            )
        }
    }

    pub unsafe fn internalize_json_property<const REVIVER_MODE: u32, const N: u32>(
        this: *mut Self,
        holder: DirectHandle<JSReceiver>,
        name: DirectHandle<String>,
        val_node: MaybeHandle<Object>,
        snapshot: DirectHandle<Object>,
    ) -> MaybeHandle<Object> {
        rt::scoped!(HandleScope, outer_scope = HandleScope::new((*this).isolate));
        let mut value = Handle::<Object>::new();
        if !Object::get_property_or_element(
            (*this).isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(holder),
            DirectHandle::<Name>::from_direct_handle(name),
        )
        .to(&raw mut value)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // When reviver_mode == WithSource, the source text is passed
        // to the reviver if the reviver has not mucked with the originally parsed
        // value.
        let mut reviver_mode = ReviverMode::WithoutContext;
        if REVIVER_MODE == ReviverMode::WithSource as u32
            && !Object::same_value(value.deref_object(), snapshot.deref_object())
        {
            reviver_mode = Self::no_source(ReviverMode::reviver_mode(REVIVER_MODE));
        } else {
            reviver_mode = ReviverMode::reviver_mode(REVIVER_MODE);
        }
        if is_js_receiver(value.deref_object()) {
            // Value is non-primitive, so we may have to recurse deeper.
            let object = cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(value);
            let is_array = Object::is_array(DirectHandle::<Object>::from_handle_js_receiver(object));
            if is_array.is_nothing() {
                return MaybeHandle::new();
            }
            if Maybe::<bool>::from_just(&raw const is_array) {
                let mut length_object = DirectHandle::<Object>::new();
                if !Object::get_length_from_array_like((*this).isolate, DirectHandle::<JSReceiver>::from_handle(object))
                    .to(&raw mut length_object)
                {
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                }
                let length = Object::number_value_object(length_object.deref_object());
                if matches!(reviver_mode, ReviverMode::WithSource) {
                    let val_nodes_and_snapshots =
                        cast::<Handle<Object>, Handle<FixedArray>, FixedArray, Object>(val_node.to_handle_checked());
                    let snapshot_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(
                        &mut FixedArrayBase::ulength(val_nodes_and_snapshots.arrow().arrow() as *const FixedArrayBase),
                    ) / 2;
                    let mut i: u32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope = rt::scoped(HandleScope::new((*this).isolate));
                            let index =
                                DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                    i as f64,
                                ));
                            let index_name = FactoryBase::<Factory>::number_to_string_with_number(
                                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                index,
                                NumberCacheMode::Both,
                            );
                            // Even if the array pointer snapshot matched, it's possible the
                            // array had new elements added that are not in the snapshotted
                            // elements.
                            let rv: bool = if i < snapshot_length {
                                Self::recurse_and_apply::<
                                    { ReviverMode::WithSource as u32 },
                                    { ReviverMode::WithoutSource as u32 },
                                >(
                                    this,
                                    object,
                                    index_name,
                                    handle::<TaggedObject, Object>(
                                        <TaggedArrayBase<FixedArray, Object>>::get(
                                            val_nodes_and_snapshots.arrow().arrow()
                                                as *const TaggedArrayBase<FixedArray, Object>,
                                            i * 2,
                                        ),
                                        (*this).isolate,
                                    ),
                                    handle::<TaggedObject, Object>(
                                        <TaggedArrayBase<FixedArray, Object>>::get(
                                            val_nodes_and_snapshots.arrow().arrow()
                                                as *const TaggedArrayBase<FixedArray, Object>,
                                            i * 2 + 1,
                                        ),
                                        (*this).isolate,
                                    ),
                                )
                            } else {
                                Self::recurse_and_apply::<
                                    { ReviverMode::WithoutSource as u32 },
                                    { ReviverMode::WithoutSource as u32 },
                                >(
                                    this, object, index_name, Handle::<Object>::new(), Handle::<Object>::new()
                                )
                            };
                            if !rv {
                                return MaybeHandle::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    let mut i: i32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope = rt::scoped(HandleScope::new((*this).isolate));
                            let index =
                                DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                    i as f64,
                                ));
                            let index_name = FactoryBase::<Factory>::number_to_string_with_number(
                                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                index,
                                NumberCacheMode::Both,
                            );
                            if !Self::recurse_and_apply::<N, N>(
                                this,
                                object,
                                index_name,
                                Handle::<Object>::new(),
                                Handle::<Object>::new(),
                            ) {
                                return MaybeHandle::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
            } else {
                let mut contents = DirectHandle::<FixedArray>::new();
                if !KeyAccumulator::get_keys_isolate(
                    (*this).isolate,
                    DirectHandle::<JSReceiver>::from_handle(object),
                    KeyCollectionMode::OwnOnly,
                    ENUMERABLE_STRINGS,
                    GetKeysConversion::ConvertToString,
                    false,
                    false,
                )
                .to_direct_handle(&raw mut contents)
                {
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                }
                if matches!(reviver_mode, ReviverMode::WithSource) {
                    let val_nodes_and_snapshots =
                        cast::<Handle<Object>, Handle<ObjectTwoHashTable>, ObjectTwoHashTable, Object>(
                            val_node.to_handle_checked(),
                        );
                    let contents_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                        contents.arrow().arrow().arrow() as *const FixedArrayBase,
                    ));
                    for i in 0..contents_len {
                        let _inner_scope = rt::scoped(HandleScope::new((*this).isolate));
                        let key_name = Handle::<String>::with_object(
                            cast::<TaggedObject, Tagged<String>, String, Object>(
                                <TaggedArrayBase<FixedArray, Object>>::get(
                                    contents.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                    i,
                                ),
                            ),
                            (*this).isolate,
                        );
                        let mut property_val_node_and_snapshot = ObjectMultiHashTableBase::lookup(
                            val_nodes_and_snapshots.arrow().arrow() as *mut ObjectMultiHashTableBase,
                            DirectHandle::<Object>::from_handle_string(key_name),
                        );
                        let property_val_node = Handle::<Object>::with_object_object(
                            *array::<TaggedObject, 2>::index(&raw mut property_val_node_and_snapshot, 0),
                            (*this).isolate,
                        );
                        let property_snapshot = Handle::<Object>::with_object_object(
                            *array::<TaggedObject, 2>::index(&raw mut property_val_node_and_snapshot, 1),
                            (*this).isolate,
                        );
                        // Even if the object pointer snapshot matched, it's possible the
                        // object had new properties added that are not in the snapshotted
                        // contents.
                        let rv: bool = if !is_the_hole_object(property_snapshot.deref_object()) {
                            Self::recurse_and_apply::<
                                { ReviverMode::WithSource as u32 },
                                { ReviverMode::WithoutSource as u32 },
                            >(this, object, key_name, property_val_node, property_snapshot)
                        } else {
                            Self::recurse_and_apply::<
                                { ReviverMode::WithoutSource as u32 },
                                { ReviverMode::WithoutSource as u32 },
                            >(
                                this, object, key_name, Handle::<Object>::new(), Handle::<Object>::new()
                            )
                        };
                        if !rv {
                            return MaybeHandle::new();
                        }
                    }
                } else {
                    let contents_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                        contents.arrow().arrow().arrow() as *const FixedArrayBase,
                    ));
                    for i in 0..contents_len {
                        let _inner_scope = rt::scoped(HandleScope::new((*this).isolate));
                        let key_name = Handle::<String>::with_object(
                            cast::<TaggedObject, Tagged<String>, String, Object>(
                                <TaggedArrayBase<FixedArray, Object>>::get(
                                    contents.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                    i,
                                ),
                            ),
                            (*this).isolate,
                        );
                        if !Self::recurse_and_apply::<N, N>(
                            this,
                            object,
                            key_name,
                            Handle::<Object>::new(),
                            Handle::<Object>::new(),
                        ) {
                            return MaybeHandle::new();
                        }
                    }
                }
            }
        }
        // Done recursing.

        if matches!(reviver_mode, ReviverMode::WithoutContext) {
            let mut args: [DirectHandle<Object>; 2] =
                [DirectHandle::<Object>::from_direct_handle(name), DirectHandle::<Object>::from_handle(value)];
            let mut result = Handle::<Object>::new();
            if !Execution::call(
                (*this).isolate,
                DirectHandle::<Object>::from_handle_js_receiver((*this).reviver),
                DirectHandle::<Object>::from_direct_handle_js_receiver(holder),
                vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut args).to_object_direct_handle_vector(),
            )
            .to(&raw mut result)
            {
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeHandle::from_handle::<Object>(HandleScope::close_and_escape_object_handle(
                &raw mut outer_scope,
                result,
            ));
        }
        let context = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            Isolate::factory((*this).isolate),
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if matches!(reviver_mode, ReviverMode::WithSource) {
            let val = val_node.to_handle_checked();
            if is_string(val.deref_object()) {
                JSReceiver::create_data_property(
                    (*this).isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(context),
                    DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::source_string::<
                        Isolate,
                    >(Isolate::factory(
                        (*this).isolate,
                    )
                        as *mut FactoryBase<Factory>)),
                    DirectHandle::<Object>::from_handle(val),
                    just_move::<ShouldThrow>(ShouldThrow::ThrowOnError),
                )
                .check();
            }
        }
        let mut args: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::from_direct_handle(name),
            DirectHandle::<Object>::from_handle(value),
            DirectHandle::<Object>::from_direct_handle_js_object(context),
        ];
        let mut result = Handle::<Object>::new();
        if !Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_receiver((*this).reviver),
            DirectHandle::<Object>::from_direct_handle_js_receiver(holder),
            vector_of_array_ref::<DirectHandle<Object>, 3>(&raw mut args).to_object_direct_handle_vector(),
        )
        .to(&raw mut result)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle::<Object>(HandleScope::close_and_escape_object_handle(&raw mut outer_scope, result))
    }

    pub unsafe fn recurse_and_apply<const REVIVER_MODE: u32, const N: u32>(
        this: *mut Self,
        holder: Handle<JSReceiver>,
        name: Handle<String>,
        val_node: Handle<Object>,
        snapshot: Handle<Object>,
    ) -> bool {
        stack_check!((*this).isolate, false);
        let mut result = DirectHandle::<Object>::new();
        if !Self::internalize_json_property::<REVIVER_MODE, N>(
            this,
            DirectHandle::<JSReceiver>::from_handle(holder),
            DirectHandle::<String>::from_handle(name),
            MaybeHandle::<Object>::from_handle::<Object>(val_node),
            DirectHandle::<Object>::from_handle(snapshot),
        )
        .to_direct_handle(&raw mut result)
        {
            return false;
        }
        let change_result: Maybe<bool> = if is_undefined_object(result.deref_object()) {
            JSReceiver::delete_property_or_element(
                (*this).isolate,
                DirectHandle::<JSReceiver>::from_handle(holder),
                DirectHandle::<Name>::from_handle_string(name),
                LanguageMode::Sloppy,
            )
        } else {
            let mut desc = PropertyDescriptor::new();
            PropertyDescriptor::set_value(
                &raw mut desc,
                cast::<DirectHandle<Object>, DirectHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
                    result,
                ),
            );
            PropertyDescriptor::set_configurable(&raw mut desc, true);
            PropertyDescriptor::set_enumerable(&raw mut desc, true);
            PropertyDescriptor::set_writable(&raw mut desc, true);
            JSReceiver::define_own_property(
                (*this).isolate,
                DirectHandle::<JSReceiver>::from_handle(holder),
                DirectHandle::<Object>::from_handle_string(name),
                &raw mut desc,
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            )
        };
        maybe_return!(change_result, false);
        true
    }
}

pub trait Construct: Sized {
    unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: optional_2<ScriptDetails, OptionalMoveBaseScriptDetails>,
    );
}

impl Construct for JsonParser<u8> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: optional_2<ScriptDetails, OptionalMoveBaseScriptDetails>,
    ) {
        JsonParser::<u8>::construct(this, isolate, source, script_details)
    }
}

impl Construct for JsonParser<u16> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: optional_2<ScriptDetails, OptionalMoveBaseScriptDetails>,
    ) {
        JsonParser::<u16>::construct(this, isolate, source, script_details)
    }
}

pub trait GetErrorMessageWithEllipses: Sized {
    unsafe fn get_error_message_with_ellipses(
        this: *mut Self,
        arg: *mut DirectHandle<Object>,
        arg2: *mut DirectHandle<Object>,
        pos: i32,
    ) -> MessageTemplate;
}

impl GetErrorMessageWithEllipses for JsonParser<u8> {
    #[inline(always)]
    unsafe fn get_error_message_with_ellipses(
        this: *mut Self,
        arg: *mut DirectHandle<Object>,
        arg2: *mut DirectHandle<Object>,
        pos: i32,
    ) -> MessageTemplate {
        JsonParser::<u8>::get_error_message_with_ellipses(this, arg, arg2, pos)
    }
}

impl GetErrorMessageWithEllipses for JsonParser<u16> {
    #[inline(always)]
    unsafe fn get_error_message_with_ellipses(
        this: *mut Self,
        arg: *mut DirectHandle<Object>,
        arg2: *mut DirectHandle<Object>,
        pos: i32,
    ) -> MessageTemplate {
        JsonParser::<u16>::get_error_message_with_ellipses(this, arg, arg2, pos)
    }
}

pub trait CalculateFileLocation: Sized {
    unsafe fn calculate_file_location(
        this: *mut Self,
        line: *mut DirectHandle<Object>,
        column: *mut DirectHandle<Object>,
    );
}

impl CalculateFileLocation for JsonParser<u8> {
    #[inline(always)]
    unsafe fn calculate_file_location(
        this: *mut Self,
        line: *mut DirectHandle<Object>,
        column: *mut DirectHandle<Object>,
    ) {
        JsonParser::<u8>::calculate_file_location(this, line, column)
    }
}

impl CalculateFileLocation for JsonParser<u16> {
    #[inline(always)]
    unsafe fn calculate_file_location(
        this: *mut Self,
        line: *mut DirectHandle<Object>,
        column: *mut DirectHandle<Object>,
    ) {
        JsonParser::<u16>::calculate_file_location(this, line, column)
    }
}

pub trait GetTokenForCharacter: Sized {
    unsafe fn get_token_for_character(c: Self) -> JsonToken;
}

pub unsafe fn get_token_for_character_u8(c: u8) -> JsonToken {
    if c as i32 <= Latin1::MAX_CHAR as i32 {
        *(ONE_CHAR_JSON_TOKENS.p() as *const JsonToken).offset(c as isize)
    } else {
        JsonToken::ILLEGAL
    }
}

pub unsafe fn get_token_for_character_u16(c: u16) -> JsonToken {
    if c <= Latin1::MAX_CHAR {
        *(ONE_CHAR_JSON_TOKENS.p() as *const JsonToken).offset(c as isize)
    } else {
        JsonToken::ILLEGAL
    }
}

impl GetTokenForCharacter for u8 {
    #[inline(always)]
    unsafe fn get_token_for_character(c: Self) -> JsonToken { get_token_for_character_u8(c) }
}

impl GetTokenForCharacter for u16 {
    #[inline(always)]
    unsafe fn get_token_for_character(c: Self) -> JsonToken { get_token_for_character_u16(c) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNextNonWhitespaceTokenClosure<Char> {
    pub local_next: *mut JsonToken,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> GetNextNonWhitespaceTokenClosure<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: Char) -> bool
    where
        Char: GetTokenForCharacter,
    {
        let current = <Char as GetTokenForCharacter>::get_token_for_character(c);
        let result = !matches!(current, JsonToken::WHITESPACE);
        if result {
            *(*this).local_next = current;
        }
        result
    }
}

impl<Char: Copy> Call<Char, bool, 0, (), 0> for GetNextNonWhitespaceTokenClosure<Char>
where
    Char: GetTokenForCharacter,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, c: Char) -> bool { GetNextNonWhitespaceTokenClosure::<Char>::call(this, c) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScanJsonPropertyKeyClosure<Char> {
    pub index: *mut u32,
    pub _of: std::marker::PhantomData<Char>,
}

impl ScanJsonPropertyKeyClosure<u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> bool {
        !is_decimal_digit(c as u32) || !try_add_array_index_char_u8((*this).index, c)
    }
}

impl ScanJsonPropertyKeyClosure<u16> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u16) -> bool {
        !is_decimal_digit(c as u32) || !try_add_array_index_char_u16((*this).index, c)
    }
}

impl Call<u8, bool, 0, (), 0> for ScanJsonPropertyKeyClosure<u8> {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: u8) -> bool { ScanJsonPropertyKeyClosure::<u8>::call(this, c) }
}

impl Call<u16, bool, 0, (), 0> for ScanJsonPropertyKeyClosure<u16> {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: u16) -> bool { ScanJsonPropertyKeyClosure::<u16>::call(this, c) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedPropertyValueIterator {
    /// We need to store both the current iterator and the iterator end, since we
    /// don't want to iterate past the end on operator++ if the last property is an
    /// index property.
    pub it: *const JsonProperty,
    pub end: *const JsonProperty,
}

impl NamedPropertyValueIterator {
    #[inline]
    pub unsafe fn new(it: *const JsonProperty, end: *const JsonProperty) -> Self { Self { it, end } }

    #[inline]
    pub unsafe fn get_next(this: *mut Self) -> TaggedObject {
        let value = (*(*this).it).value.deref_object();
        loop {
            (*this).it = (*this).it.add(1);
            if !((*this).it != (*this).end && (*(*this).it).string.is_index()) {
                break;
            }
        }
        value
    }
}

pub trait GetNext: Sized {
    unsafe fn get_next(this: *mut Self) -> TaggedObject;
}

impl GetNext for NamedPropertyValueIterator {
    #[inline(always)]
    unsafe fn get_next(this: *mut Self) -> TaggedObject { NamedPropertyValueIterator::get_next(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedPropertyIterator<Char> {
    pub parser: *mut JsonParser<Char>,
    pub start: *const JsonProperty,
    pub it: *const JsonProperty,
    pub end: *const JsonProperty,
}

pub const SUPPORTS_RAW_KEYS: bool = true;

pub const MAY_HAVE_DUPLICATE_KEYS: bool = true;

impl<Char: Copy> NamedPropertyIterator<Char> {
    #[inline]
    pub unsafe fn new(parser: *mut JsonParser<Char>, it: *const JsonProperty, end: *const JsonProperty) -> Self {
        let mut this = Self { parser, start: std::ptr::null::<JsonProperty>(), it, end };
        while this.it != this.end && (*this.it).string.is_index() {
            this.it = this.it.add(1);
        }
        this.start = this.it;
        this
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self) {
        loop {
            (*this).it = (*this).it.add(1);
            if !((*this).it != (*this).end && (*(*this).it).string.is_index()) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).it == (*this).end }

    #[inline]
    pub unsafe fn get_key_chars(this: *mut Self) -> ConstVector<Char> {
        JsonParser::<Char>::get_key_chars((*this).parser, (*(*this).it).string)
    }

    #[inline]
    pub unsafe fn get_key(this: *mut Self, expected_key_hint: Handle<String>) -> Handle<InternalizedString>
    where
        JsonParser<Char>: MakeString,
    {
        cast::<Handle<String>, Handle<InternalizedString>, InternalizedString, String>(
            <JsonParser<Char> as MakeString>::make_string(
                (*this).parser,
                &raw const (*(*this).it).string,
                expected_key_hint,
            ),
        )
    }

    #[inline]
    pub unsafe fn get_value(this: *mut Self, will_revisit_value: bool) -> Handle<Object> {
        // Revisiting values is free, so we don't need to cache the value anywhere.
        (*(*this).it).value
    }

    #[inline]
    pub unsafe fn revisit_values(this: *mut Self) -> NamedPropertyValueIterator {
        NamedPropertyValueIterator::new((*this).start, (*this).end)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserBuildJsonArrayClosure<Char> {
    pub this_: *mut JsonParser<Char>,
    pub start: usize,
}

impl<Char: Copy> JsonParserBuildJsonArrayClosure<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> f64 {
        Object::number_value_object(
            (*SmallVectorObjectHandleAllocator128::index(
                &raw mut (*(*this).this_).element_stack,
                (*this).start.wrapping_add(i as usize),
            ))
            .deref_object(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserBuildJsonArrayClosure_2<Char> {
    pub this_: *mut JsonParser<Char>,
    pub start: usize,
}

impl<Char: Copy> JsonParserBuildJsonArrayClosure_2<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: u32) -> TaggedObject {
        (*SmallVectorObjectHandleAllocator128::index(
            &raw mut (*(*this).this_).element_stack,
            (*this).start.wrapping_add(i as usize),
        ))
        .deref_object()
    }
}

pub trait Check<Char, const TOKEN: u8, const N: u8, const M: u16>: Sized {
    unsafe fn check(this: *mut Self, cursor: *mut LocalCursor<Char>) -> bool;
}

impl<const N: u8, const N_2: u8> Check<u8, N, N_2, 0> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn check(this: *mut Self, cursor: *mut LocalCursor<u8>) -> bool {
        JsonParser::<u8>::check_with_cursor::<N_2>(this, cursor)
    }
}

impl<const N: u8, const N_2: u16> Check<u16, N, 0, N_2> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn check(this: *mut Self, cursor: *mut LocalCursor<u16>) -> bool {
        JsonParser::<u16>::check_with_cursor_u16_local_cursor_ref::<N_2>(this, cursor)
    }
}

pub trait ExpectNext<Char, const TOKEN: u8, const N: u8, const M: u16>: Sized {
    unsafe fn expect_next(
        this: *mut Self,
        cursor: *mut LocalCursor<Char>,
        error_message: optional<MessageTemplate>,
    ) -> bool;
}

impl<T: Copy, const N: u8, const M: u16> ExpectNext<T, { JsonToken::COLON as u8 }, N, M> for JsonParser<T>
where
    Self: Check<T, { JsonToken::COLON as u8 }, N, M> + GetErrorMessageWithEllipses + CalculateFileLocation,
    *const T: CompareCharsEqualUnsigned<u8>,
{
    #[inline(always)]
    unsafe fn expect_next(
        this: *mut Self,
        cursor: *mut LocalCursor<T>,
        error_message: optional<MessageTemplate>,
    ) -> bool {
        JsonParser::<T>::expect_next_local_cursor::<{ JsonToken::COLON as u8 }, N, M>(this, cursor, error_message)
    }
}

impl<T: Copy, const N: u8, const M: u16> ExpectNext<T, { JsonToken::STRING as u8 }, N, M> for JsonParser<T>
where
    Self: Check<T, { JsonToken::STRING as u8 }, N, M> + GetErrorMessageWithEllipses + CalculateFileLocation,
    *const T: CompareCharsEqualUnsigned<u8>,
{
    #[inline(always)]
    unsafe fn expect_next(
        this: *mut Self,
        cursor: *mut LocalCursor<T>,
        error_message: optional<MessageTemplate>,
    ) -> bool {
        JsonParser::<T>::expect_next_local_cursor::<{ JsonToken::STRING as u8 }, N, M>(this, cursor, error_message)
    }
}

impl ExpectNext<u8, { JsonToken::EOS as u8 }, 0, 0> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn expect_next(
        this: *mut Self,
        cursor: *mut LocalCursor<u8>,
        error_message: optional<MessageTemplate>,
    ) -> bool {
        JsonParser::<u8>::expect_next_local_cursor_u8(this, cursor, error_message)
    }
}

impl ExpectNext<u16, { JsonToken::EOS as u8 }, 0, 0> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn expect_next(
        this: *mut Self,
        cursor: *mut LocalCursor<u16>,
        error_message: optional<MessageTemplate>,
    ) -> bool {
        JsonParser::<u16>::expect_next_local_cursor_u16(this, cursor, error_message)
    }
}

pub unsafe fn get_fast_key_chars(
    isolate: *mut Isolate,
    key: Tagged<String>,
    map: Tagged<Map>,
    no_gc: PerThreadAssertScopeEmpty<false>,
) -> *const u8 {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    if map.base.base.eq(roots.internalized_one_byte_string_map().base.base.base) {
        SeqOneByteString::get_chars(
            cast::<Tagged<String>, Tagged<SeqOneByteString>, SeqOneByteString, String>(key).arrow(),
            no_gc,
        )
    } else {
        ExternalOneByteString::get_chars(
            cast::<Tagged<String>, Tagged<ExternalOneByteString>, ExternalOneByteString, String>(key).arrow(),
        )
    }
}

pub trait ParseFastJsonObjectProperties<Char>: Sized {
    unsafe fn parse_fast_json_object_properties(
        this: *mut Self,
        cont: *mut JsonContinuation<Char>,
        first_token_msg: MessageTemplate,
        descriptors: Handle<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool;
}

impl ParseFastJsonObjectProperties<u8> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn parse_fast_json_object_properties(
        this: *mut Self,
        cont: *mut JsonContinuation<u8>,
        first_token_msg: MessageTemplate,
        descriptors: Handle<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool {
        JsonParser::<u8>::parse_fast_json_object_properties(this, cont, first_token_msg, descriptors, nof_descriptors)
    }
}

impl ParseFastJsonObjectProperties<u16> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn parse_fast_json_object_properties(
        this: *mut Self,
        cont: *mut JsonContinuation<u16>,
        first_token_msg: MessageTemplate,
        descriptors: Handle<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool {
        JsonParser::<u16>::parse_fast_json_object_properties(this, cont, first_token_msg, descriptors, nof_descriptors)
    }
}

pub trait ParseJsonNumberAsDoubleOrSmi: Sized {
    unsafe fn parse_json_number_as_double_or_smi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
    ) -> bool;
}

impl ParseJsonNumberAsDoubleOrSmi for JsonParser<u8> {
    #[inline(always)]
    unsafe fn parse_json_number_as_double_or_smi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
    ) -> bool {
        JsonParser::<u8>::parse_json_number_as_double_or_smi(this, result_double, result_smi)
    }
}

impl ParseJsonNumberAsDoubleOrSmi for JsonParser<u16> {
    #[inline(always)]
    unsafe fn parse_json_number_as_double_or_smi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
    ) -> bool {
        JsonParser::<u16>::parse_json_number_as_double_or_smi(this, result_double, result_smi)
    }
}

pub trait ParseGeneralJsonNumberAsDoubleOrSmi<Char>: Sized {
    unsafe fn parse_general_json_number_as_double_or_smi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
        start: *const Char,
    ) -> bool;
}

impl ParseGeneralJsonNumberAsDoubleOrSmi<u8> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn parse_general_json_number_as_double_or_smi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
        start: *const u8,
    ) -> bool {
        JsonParser::<u8>::parse_general_json_number_as_double_or_smi(this, result_double, result_smi, start)
    }
}

impl ParseGeneralJsonNumberAsDoubleOrSmi<u16> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn parse_general_json_number_as_double_or_smi(
        this: *mut Self,
        result_double: *mut f64,
        result_smi: *mut i32,
        start: *const u16,
    ) -> bool {
        JsonParser::<u16>::parse_general_json_number_as_double_or_smi(this, result_double, result_smi, start)
    }
}

pub unsafe fn matches_<Char: Copy>(chars: ConstVector<Char>, string: DirectHandle<String>) -> bool
where
    *const u8: CompareCharsEqual<Char>,
    *const u16: CompareCharsEqual<Char>,
{
    String::is_equal_to::<Char, { EqualityType::WholeString as i32 }>(string.arrow().arrow().arrow(), chars)
}

pub trait MakeString: Sized {
    unsafe fn make_string(this: *mut Self, string: *const JsonString, hint: Handle<String>) -> Handle<String>;
}

impl MakeString for JsonParser<u8> {
    #[inline(always)]
    unsafe fn make_string(this: *mut Self, string: *const JsonString, hint: Handle<String>) -> Handle<String> {
        JsonParser::<u8>::make_string(this, string, hint)
    }
}

impl MakeString for JsonParser<u16> {
    #[inline(always)]
    unsafe fn make_string(this: *mut Self, string: *const JsonString, hint: Handle<String>) -> Handle<String> {
        JsonParser::<u16>::make_string(this, string, hint)
    }
}

pub trait DecodeString<SinkChar>: Sized {
    unsafe fn decode_string(this: *mut Self, sink: *mut SinkChar, start: u32, length: u32);
}

impl DecodeString<u8> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn decode_string(this: *mut Self, sink: *mut u8, start: u32, length: u32) {
        JsonParser::<u8>::decode_string_ptr_u8(this, sink, start, length)
    }
}

impl DecodeString<u16> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn decode_string(this: *mut Self, sink: *mut u16, start: u32, length: u32) {
        JsonParser::<u8>::decode_string_ptr_u16(this, sink, start, length)
    }
}

impl DecodeString<u8> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn decode_string(this: *mut Self, sink: *mut u8, start: u32, length: u32) {
        JsonParser::<u16>::decode_string_ptr_u8(this, sink, start, length)
    }
}

impl DecodeString<u16> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn decode_string(this: *mut Self, sink: *mut u16, start: u32, length: u32) {
        JsonParser::<u16>::decode_string_ptr_u16(this, sink, start, length)
    }
}

pub trait ScanJsonString: Sized {
    unsafe fn scan_json_string(this: *mut Self, needs_internalization: bool) -> JsonString;
}

impl ScanJsonString for JsonParser<u8> {
    #[inline(always)]
    unsafe fn scan_json_string(this: *mut Self, needs_internalization: bool) -> JsonString {
        JsonParser::<u8>::scan_json_string(this, needs_internalization)
    }
}

impl ScanJsonString for JsonParser<u16> {
    #[inline(always)]
    unsafe fn scan_json_string(this: *mut Self, needs_internalization: bool) -> JsonString {
        JsonParser::<u16>::scan_json_string(this, needs_internalization)
    }
}
