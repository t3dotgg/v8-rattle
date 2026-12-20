// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-stringifier.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_locker::Construct;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE};
use crate::lib::absl::functional::overload::{OverloadIsFastKeyClosure, OverloadSerializeJSPrimitiveWrapperClosure};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::optional::{
    OptionalDestructBaseTrue, OptionalMoveBaseZone, OptionalStorageBaseZone, OptionalU16FastJsonStringifier,
    OptionalU16VectorZoneList, OptionalU8VectorZoneList, __optional_move_base, optional_2,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::vector::VectorObjectHandlePairAllocator;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::bounds::{is_in_range_3, is_in_range_u8_u8};
use crate::src::base::logging::{check, cmp_lt_impl_lhs, unreachable, v8_fatal};
use crate::src::base::macros::round_up_usize;
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, array_vector, one_byte_vector_with_length, vector_of_array_ref};
use crate::src::builtins::builtins::Builtin;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    AllocationHint, AllocationType, BITS_PER_BYTE, MAX_UINT32, NewJSObjectType, ShouldThrow, TAGGED_SIZE, WhereToStart,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, StackLimitCheck, assign_return_on_exception};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, indirect_handle};
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::numbers::conversions::{
    DOUBLE_TO_RADIX_MAX_CHARS, double_to_radix_string_view, double_to_string_view, double_to_uint32, int_to_string_view,
};
use crate::src::objects::{heap_object, instance_type};
use crate::src::objects::casting::{cast, try_cast_js_any_handle};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::descriptor_array::{DescriptorArray, FastIterableState};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_external_string_heap_object, is_js_array, is_js_function, is_js_object, is_js_object_exact,
    is_js_primitive_wrapper, is_string, is_string_heap_object, is_symbol, is_symbol_heap_object,
};
use crate::src::objects::instance_type::{is_bigint, is_js_proxy, is_js_receiver};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_raw_json::JSRawJson;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{
    CastTraitsSharedFunctionInfo, Object, is_callable, is_callable_heap_object, is_custom_elements_receiver_map,
};
use crate::src::objects::oddball::{Null, Oddball, Undefined, is_boolean};
use crate::src::objects::oddball_predicates::{
    is_exception_hole_object, is_the_hole_object, is_true_object, is_undefined_object,
};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE, PropertyCellType, PropertyDetails, PropertyLocation};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::memset_tagged;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalTwoByteString, GetCharVector, GetChars, GetChars_2, InternalizedString,
    SeqOneByteString, SeqTwoByteString, SlicedString, String, StringEncoding, ThinString,
};
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedJSPrototype, TaggedMaybeObject, TaggedObject, TaggedSmi, TaggedUnion,
};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::union::{Union, UnionHeapNumberBigInt, UnionHeapNumberFixedArrayBase};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::memcopy::{CopyChars, copy_chars_u16_u16, copy_chars_u8_u16_2, copy_chars_u8_u8};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::highway::src::hwy::ops::generic_ops::{eq, lt};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    all_false, and, find_known_first_true, load_u, or_mask128, set_u16, set_u8,
};

pub static JSON_STRINGIFIER_ZONE_NAME: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"json-stringifier-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStringifier {
    pub isolate: *mut Isolate,
    pub encoding: StringEncoding,
    pub property_list: Handle<FixedArray>,
    pub replacer_function: Handle<JSReceiver>,
    pub one_byte_ptr: *mut u8,
    pub gap: *mut u16,
    pub two_byte_ptr: *mut u16,
    pub part_ptr: *mut rt::c_void,
    pub indent: i32,
    pub part_length: usize,
    pub current_index: usize,
    pub stack_nesting_level: i32,
    pub overflowed: bool,
    pub need_stack: bool,
    pub stack: VectorObjectHandlePairAllocator,
    pub key_cache: SimplePropertyKeyCache,
    pub one_byte_array: [u8; JsonStringifier::INITIAL_PART_LENGTH],
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JsonStringifierResult {
    UNCHANGED,
    SUCCESS,
    EXCEPTION,
    NEED_STACK,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoExtendBuilder<DestChar> {
    pub current_index: *mut usize,
    pub start: *mut DestChar,
    pub cursor: *mut DestChar,
}

impl<DestChar: Copy> NoExtendBuilder<DestChar> {
    #[inline]
    pub unsafe fn new(start: *mut DestChar, current_index: *mut usize) -> Self {
        Self { current_index, start, cursor: start }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(*this).current_index =
            (*(*this).current_index).wrapping_add(rt::ptr_diff((*this).cursor, (*this).start) as usize);
    }

    #[inline(always)]
    pub unsafe fn append(this: *mut Self, c: DestChar) {
        let v = (*this).cursor;
        (*this).cursor = v.add(1);
        *v = c;
    }

    #[inline(always)]
    pub unsafe fn append_string(this: *mut Self, str_: basic_string_view<i8, CharTraitsI8>)
    where
        *mut DestChar: CopyChars<u8>,
    {
        Self::append_chars(this, ConstVector::<u8>::with_data(str_.data() as *const u8, str_.length()), str_.length());
    }

    /// Appends all of the chars from the provided span, but only increases the
    /// cursor by `length`. This allows oversizing the span to the nearest
    /// convenient multiple, allowing CopyChars to run slightly faster.
    #[inline(always)]
    pub unsafe fn append_chars(this: *mut Self, chars: ConstVector<u8>, length: usize)
    where
        *mut DestChar: CopyChars<u8>,
    {
        <*mut DestChar as CopyChars<u8>>::copy_chars((*this).cursor, chars.begin(), chars.size());
        (*this).cursor = (*this).cursor.add(length);
    }

    #[inline(always)]
    pub unsafe fn append_substring<SrcChar: Copy>(this: *mut Self, src: *const SrcChar, from: usize, to: usize)
    where
        *mut DestChar: CopyChars<SrcChar>,
    {
        if from == to {
            return;
        }
        let count = to.wrapping_sub(from);
        <*mut DestChar as CopyChars<SrcChar>>::copy_chars((*this).cursor, src.add(from), count);
        (*this).cursor = (*this).cursor.add(count);
    }
}

impl NoExtendBuilder<u8> {
    #[inline(always)]
    pub unsafe fn append_c_string(this: *mut Self, s: *const i8) {
        let mut u = s as *const u8;
        while *u != 0 {
            Self::append(this, *u);
            u = u.add(1);
        }
    }
}

impl NoExtendBuilder<u16> {
    #[inline(always)]
    pub unsafe fn append_c_string(this: *mut Self, s: *const i8) {
        let mut u = s as *const u8;
        while *u != 0 {
            Self::append(this, *u as u16);
            u = u.add(1);
        }
    }
}

impl<DestChar: Copy> rt::Destroy for NoExtendBuilder<DestChar> {
    #[inline(always)]
    unsafe fn destroy(this: *mut NoExtendBuilder<DestChar>) { NoExtendBuilder::<DestChar>::destroy(this) }
}

/// A cache of recently seen property keys which were simple. Simple means:
///
/// - Internalized, sequential, one-byte string
/// - Contains no characters which need escaping
///
/// This can be helpful because it's common for JSON to have lists of similar
/// objects. Since property keys are internalized, we will see identical key
/// pointers again and again, and we can use a fast path to copy those keys to
/// the output. However, strings can be externalized any time JS runs, so the
/// caller is responsible for checking whether a string is still the expected
/// type. This cache is cleared on GC, since the GC could move those strings.
/// Using Handles for the cache has been tried, but is too expensive to set up
/// when JSON.stringify is called for tiny inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplePropertyKeyCache {
    pub isolate: *mut Isolate,
    pub keys: [u32; SimplePropertyKeyCache::SIZE],
}

impl SimplePropertyKeyCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        Self::clear(this);
        LocalHeap::add_gc_epilogue_callback(
            Isolate::main_thread_local_heap(isolate),
            Some(Self::update_pointers_callback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LocalHeap::remove_gc_epilogue_callback(
            Isolate::main_thread_local_heap((*this).isolate),
            Some(Self::update_pointers_callback),
            this as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn try_insert(this: *mut Self, string: Tagged<String>) {
        let roots = ReadOnlyRoots::from_isolate((*this).isolate);
        if HeapObject::map(string.arrow() as *const HeapObject).base.base.eq(roots
            .internalized_one_byte_string_map()
            .base
            .base
            .base)
        {
            *(&raw mut (*this).keys as *mut u32).add(Self::get_index(this, string)) =
                Self::maybe_compress(this, string);
        }
    }

    #[inline]
    pub unsafe fn contains(this: *mut Self, string: Tagged<String>) -> bool {
        *(&raw mut (*this).keys as *mut u32).add(Self::get_index(this, string)) == Self::maybe_compress(this, string)
    }

    #[inline]
    pub unsafe fn get_index(this: *mut Self, string: Tagged<String>) -> usize {
        // Short strings are 16 bytes long in pointer-compression builds, so the
        // lower four bits of the pointer may not provide much entropy.
        (string.base.base.ptr() >> 4) & Self::INDEX_MASK
    }

    #[inline]
    pub unsafe fn maybe_compress(this: *mut Self, string: Tagged<String>) -> u32 {
        V8HeapCompressionSchemeImpl::<MainCage>::compress_object(string.base.base.ptr())
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        memset_tagged(&raw mut (*this).keys as *mut u32, TaggedMaybeObject::from_tagged_smi(Smi::zero()), Self::SIZE);
    }

    #[inline]
    pub unsafe fn update_pointers_callback(cache: *mut rt::c_void) { Self::clear(cache as *mut Self); }

    pub const SIZE_BITS: usize = 6;

    pub const SIZE: usize = (1i32 << Self::SIZE_BITS) as usize;

    pub const INDEX_MASK: usize = Self::SIZE - 1;
}

impl JsonStringifier {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).one_byte_ptr != &raw mut (*this).one_byte_array as *mut u8 {
            if !(*this).one_byte_ptr.is_null() {
                rt::operator_delete((*this).one_byte_ptr as *mut rt::c_void);
            }
        }
        if !(*this).two_byte_ptr.is_null() {
            if !(*this).two_byte_ptr.is_null() {
                rt::operator_delete((*this).two_byte_ptr as *mut rt::c_void);
            }
        }
        delete_array::<u16>((*this).gap);
        SimplePropertyKeyCache::destroy(&raw mut (*this).key_cache);
        VectorObjectHandlePairAllocator::destroy(&raw mut (*this).stack);
    }

    /// Entry point to serialize the object.
    #[inline(always)]
    pub unsafe fn serialize_object(this: *mut Self, obj: Handle<UnionHeapNumberBigInt>) -> JsonStringifierResult {
        Self::serialize__no_deferred_string_key(
            this,
            obj,
            false,
            Handle::<Object>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
        )
    }

    /// Serialize an array element.
    /// The index may serve as argument for the toJSON function.
    #[inline(always)]
    pub unsafe fn serialize_element(
        this: *mut Self,
        isolate: *mut Isolate,
        object: Handle<UnionHeapNumberBigInt>,
        i: i32,
    ) -> JsonStringifierResult {
        Self::serialize__no_deferred_string_key(
            this,
            object,
            false,
            Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(i).base), isolate),
        )
    }

    /// Serialize an object property.
    /// The key may or may not be serialized depending on the property.
    /// The key may also serve as argument for the toJSON function.
    #[inline(always)]
    pub unsafe fn serialize_property(
        this: *mut Self,
        object: Handle<UnionHeapNumberBigInt>,
        deferred_comma: bool,
        deferred_key: Handle<String>,
    ) -> JsonStringifierResult {
        Self::serialize__deferred_string_key(
            this,
            object,
            deferred_comma,
            Handle::<Object>::from_handle::<String>(deferred_key),
        )
    }

    #[inline(always)]
    pub unsafe fn append_i8<DestChar: Copy>(this: *mut Self, c: i8) {
        if size_of::<DestChar>() == 1 {
            *(*this).one_byte_ptr.add({
                let v = (*this).current_index;
                (*this).current_index = v.wrapping_add(1);
                v
            }) = c as u8;
        } else {
            // Make sure to use unsigned extension even when SrcChar == char.
            *(*this).two_byte_ptr.add({
                let v = (*this).current_index;
                (*this).current_index = v.wrapping_add(1);
                v
            }) = c as u8 as u16;
        }
        if (*this).current_index == (*this).part_length {
            Self::extend(this);
        }
    }

    #[inline(always)]
    pub unsafe fn append<DestChar: Copy>(this: *mut Self, c: u8) {
        if size_of::<DestChar>() == 1 {
            *(*this).one_byte_ptr.add({
                let v = (*this).current_index;
                (*this).current_index = v.wrapping_add(1);
                v
            }) = c;
        } else {
            // Make sure to use unsigned extension even when SrcChar == char.
            *(*this).two_byte_ptr.add({
                let v = (*this).current_index;
                (*this).current_index = v.wrapping_add(1);
                v
            }) = c as u16;
        }
        if (*this).current_index == (*this).part_length {
            Self::extend(this);
        }
    }

    #[inline(always)]
    pub unsafe fn append_u16<DestChar: Copy>(this: *mut Self, c: u16) {
        if size_of::<DestChar>() == 1 {
            *(*this).one_byte_ptr.add({
                let v = (*this).current_index;
                (*this).current_index = v.wrapping_add(1);
                v
            }) = c as u8;
        } else {
            // Make sure to use unsigned extension even when SrcChar == char.
            *(*this).two_byte_ptr.add({
                let v = (*this).current_index;
                (*this).current_index = v.wrapping_add(1);
                v
            }) = c;
        }
        if (*this).current_index == (*this).part_length {
            Self::extend(this);
        }
    }

    #[inline(always)]
    pub unsafe fn append_c_string_literal<const N: usize>(this: *mut Self, literal: *const [i8; N]) {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        if length == 1 {
            Self::append_character(this, (*literal)[0] as u8);
            return;
        }
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) && Self::current_part_can_fit(this, N) {
            let chars = literal as *const u8;
            copy_chars_u8_u8((*this).one_byte_ptr.add((*this).current_index), chars, length);
            (*this).current_index = (*this).current_index.wrapping_add(length);
            if (*this).current_index == (*this).part_length {
                Self::extend(this);
            }
            return;
        }
        Self::append_c_string_i8(this, literal as *const i8);
    }

    #[inline]
    pub unsafe fn append_substring_by_copy<SrcChar: Copy>(this: *mut Self, src: *const SrcChar, count: usize)
    where
        *mut u8: CopyChars<SrcChar>,
        *mut u16: CopyChars<SrcChar>,
    {
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            if size_of::<SrcChar>() == 1 {
                <*mut u8 as CopyChars<SrcChar>>::copy_chars(
                    (*this).one_byte_ptr.add((*this).current_index),
                    src,
                    count,
                );
            } else {
                Self::change_encoding(this);
                <*mut u16 as CopyChars<SrcChar>>::copy_chars(
                    (*this).two_byte_ptr.add((*this).current_index),
                    src,
                    count,
                );
            }
        } else {
            <*mut u16 as CopyChars<SrcChar>>::copy_chars((*this).two_byte_ptr.add((*this).current_index), src, count);
        }
        (*this).current_index = (*this).current_index.wrapping_add(count);
    }

    #[inline(never)]
    pub unsafe fn append_substring<SrcChar: Copy>(this: *mut Self, src: *const SrcChar, from: usize, to: usize)
    where
        *mut u8: CopyChars<SrcChar>,
        *mut u16: CopyChars<SrcChar>,
    {
        if from == to {
            return;
        }
        let count = to.wrapping_sub(from);
        while !Self::current_part_can_fit(this, count.wrapping_add(1)) {
            Self::extend(this);
            if (*this).overflowed {
                return;
            }
        }
        Self::append_substring_by_copy::<SrcChar>(this, src.add(from), count);
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_with_interrupt_check<T: Copy, const KIND: u8>(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: *mut u32,
    ) -> JsonStringifierResult
    where
        Self: SerializeFixedArrayElement_2<T, KIND>,
    {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate);
        let interrupt_length: u32 = 4000;
        let mut limit = length.min(interrupt_length);
        let is_holey = true;
        let bailout_on_hole: bool =
            if is_holey { !can_fast_serialize_js_array((*this).isolate, array.deref()) } else { true };
        let mut i: u32 = 0;
        loop {
            while i < limit {
                let result = <Self as SerializeFixedArrayElement_2<T, KIND>>::serialize_fixed_array_element(
                    this,
                    cast::<Tagged<FixedArrayBase>, Tagged<T>, T, FixedArrayBase>(JSObject::elements(
                        array.arrow().arrow().arrow() as *const JSObject,
                    )),
                    i,
                    array.deref(),
                    bailout_on_hole,
                );
                if !matches!(result, JsonStringifierResult::SUCCESS) {
                    *slow_path_index = i;
                    return result;
                }
                i += 1;
            }
            if i >= length {
                return JsonStringifierResult::SUCCESS;
            }
            limit = length.min(limit.wrapping_add(interrupt_length));
            if StackLimitCheck::interrupt_requested(&raw mut interrupt_check, InterruptLevel::AnyEffect)
                && is_exception_hole_object(StackGuard::handle_interrupts(
                    Isolate::stack_guard((*this).isolate),
                    InterruptLevel::AnyEffect,
                ))
            {
                return JsonStringifierResult::EXCEPTION;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_with_interrupt_check_2<T: Copy, const KIND: u8>(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: *mut u32,
    ) -> JsonStringifierResult
    where
        Self: SerializeFixedArrayElement_3<T, KIND>,
    {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate);
        let interrupt_length: u32 = 4000;
        let mut limit = length.min(interrupt_length);
        let is_holey = false;
        let bailout_on_hole: bool =
            if is_holey { !can_fast_serialize_js_array((*this).isolate, array.deref()) } else { true };
        let mut i: u32 = 0;
        loop {
            while i < limit {
                <Self as SerializeFixedArrayElement_3<T, KIND>>::serialize_fixed_array_element(
                    this,
                    cast::<Tagged<FixedArrayBase>, Tagged<T>, T, FixedArrayBase>(JSObject::elements(
                        array.arrow().arrow().arrow() as *const JSObject,
                    )),
                    i,
                    array.deref(),
                    bailout_on_hole,
                );
                i += 1;
            }
            if i >= length {
                return JsonStringifierResult::SUCCESS;
            }
            limit = length.min(limit.wrapping_add(interrupt_length));
            if StackLimitCheck::interrupt_requested(&raw mut interrupt_check, InterruptLevel::AnyEffect)
                && is_exception_hole_object(StackGuard::handle_interrupts(
                    Isolate::stack_guard((*this).isolate),
                    InterruptLevel::AnyEffect,
                ))
            {
                return JsonStringifierResult::EXCEPTION;
            }
        }
    }

    /// Returns whether any escape sequences were used.
    #[inline(always)]
    pub unsafe fn serialize_string_unchecked_<SrcChar: Copy, DestChar: Copy>(
        src: ConstVector<SrcChar>,
        dest: *mut NoExtendBuilder<DestChar>,
    ) -> bool
    where
        *mut DestChar: CopyChars<SrcChar>,
    {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        let required_escaping = false;
        let uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            src.index(i);
            i = i.wrapping_add(1);
        }
        NoExtendBuilder::<DestChar>::append_substring::<SrcChar>(dest, src.data(), uncopied_src_index, src.size());
        required_escaping
    }

    /// Returns whether any escape sequences were used.
    #[inline(always)]
    pub unsafe fn serialize_string__u8<DestChar: Copy>(
        this: *mut Self,
        string: Tagged<String>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool
    where
        Self: SerializeStringUnchecked<DestChar>,
    {
        let mut required_escaping = false;
        Self::append::<DestChar>(this, b'"');
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = String::get_char_vector(string.arrow(), no_gc);
        if Self::escaped_length_if_current_part_fits(this, vector.size()) {
            rt::scoped!(
                NoExtendBuilder<DestChar>,
                no_extend = NoExtendBuilder::<DestChar>::new(
                    ((*this).part_ptr as *mut DestChar).add((*this).current_index),
                    &raw mut (*this).current_index
                )
            );
            required_escaping =
                <Self as SerializeStringUnchecked<DestChar>>::serialize_string_unchecked_(vector, &raw mut no_extend);
        } else {
            let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                let c = *vector.at(i);
                if !do_not_escape(c) {
                    if size_of::<u8>() != 1 && is_in_range_u8_u8(c, 0, 255) {
                        // The current character is a surrogate.
                        required_escaping = true;
                        Self::append_substring::<u8>(this, vector.data(), uncopied_src_index, i);
                        rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
                        let double_to_radix_buffer = array_vector::<i8, 2200>(double_to_radix_chars);
                        if c as i32 <= 0xDBFF {
                            // The current character is a leading surrogate.
                            if i.wrapping_add(1) < vector.size() {
                                // There is a next character.
                                let next = *vector.at(i.wrapping_add(1));
                                if is_in_range_u8_u8(next, 0, 255) {
                                    // The next character is a trailing surrogate, meaning this is a
                                    // surrogate pair.
                                    Self::append::<DestChar>(this, c);
                                    Self::append::<DestChar>(this, next);
                                    i += 1;
                                } else {
                                    // The next character is not a trailing surrogate. Thus, the
                                    // current character is a lone leading surrogate.
                                    Self::append_c_string_literal::<3>(this, rt::literal(b"\\u\0"));
                                    let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                    Self::append_string(this, hex);
                                }
                            } else {
                                // There is no next character. Thus, the current character is a
                                // lone leading surrogate.
                                Self::append_c_string_literal::<3>(this, rt::literal(b"\\u\0"));
                                let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                Self::append_string(this, hex);
                            }
                        } else {
                            // The current character is a lone trailing surrogate. (If it had
                            // been preceded by a leading surrogate, we would've ended up in the
                            // other branch earlier on, and the current character would've been
                            // handled as part of the surrogate pair already.)
                            Self::append_c_string_literal::<3>(this, rt::literal(b"\\u\0"));
                            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                            Self::append_string(this, hex);
                        }
                        uncopied_src_index = i.wrapping_add(1);
                    } else {
                        required_escaping = true;
                        Self::append_substring::<u8>(this, vector.data(), uncopied_src_index, i);
                        Self::append_c_string_i8(
                            this,
                            (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
                        );
                        uncopied_src_index = i.wrapping_add(1);
                    }
                }
                i = i.wrapping_add(1);
            }
            Self::append_substring::<u8>(this, vector.data(), uncopied_src_index, vector.size());
        }
        Self::append::<DestChar>(this, b'"');
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn serialize_string_<SrcChar: Copy, DestChar: Copy>(
        this: *mut Self,
        string: Tagged<String>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool
    where
        String: GetCharVector<SrcChar>,
        *mut DestChar: CopyChars<SrcChar>,
        *mut u8: CopyChars<SrcChar>,
        *mut u16: CopyChars<SrcChar>,
    {
        let mut required_escaping = false;
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = <String as GetCharVector<SrcChar>>::get_char_vector(string.arrow(), no_gc);
        if Self::escaped_length_if_current_part_fits(this, vector.size()) {
            rt::scoped!(
                NoExtendBuilder<DestChar>,
                no_extend = NoExtendBuilder::<DestChar>::new(
                    ((*this).part_ptr as *mut DestChar).add((*this).current_index),
                    &raw mut (*this).current_index
                )
            );
            required_escaping = Self::serialize_string_unchecked_::<SrcChar, DestChar>(vector, &raw mut no_extend);
        } else {
            let uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                vector.at(i);
                i = i.wrapping_add(1);
            }
            Self::append_substring::<SrcChar>(this, vector.data(), uncopied_src_index, vector.size());
        }
        required_escaping
    }

    /// Returns whether any escape sequences were used.
    pub unsafe fn serialize_string<const RAW_JSON: bool>(this: *mut Self, mut object: Handle<String>) -> bool
    where
        Self: SerializeString<u8, u8, RAW_JSON>
            + SerializeString<u8, u16, RAW_JSON>
            + SerializeString<u16, u16, RAW_JSON>,
    {
        object = String::flatten_isolate_string_handle((*this).isolate, object, AllocationType::Young);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let string = object.deref();
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            if String::is_one_byte_representation_underneath(string) {
                return <Self as SerializeString<u8, u8, RAW_JSON>>::serialize_string_(this, string, &raw const no_gc);
            } else {
                Self::change_encoding(this);
            }
        }
        if String::is_one_byte_representation_underneath(string) {
            <Self as SerializeString<u8, u16, RAW_JSON>>::serialize_string_(this, string, &raw const no_gc)
        } else {
            <Self as SerializeString<u16, u16, RAW_JSON>>::serialize_string_(this, string, &raw const no_gc)
        }
    }

    #[inline(always)]
    pub unsafe fn append_character(this: *mut Self, c: u8) {
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            Self::append::<u8>(this, c);
        } else {
            Self::append::<u16>(this, c);
        }
    }

    #[inline(always)]
    pub unsafe fn append_c_string_i8(this: *mut Self, mut s: *const i8) {
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            while *s != 0 {
                Self::append_i8::<u8>(this, *s);
                s = s.add(1);
            }
        } else {
            while *s != 0 {
                Self::append_i8::<u16>(this, *s);
                s = s.add(1);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn append_c_string_u16(this: *mut Self, mut s: *const u16) {
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            while *s != 0 {
                Self::append_u16::<u8>(this, *s);
                s = s.add(1);
            }
        } else {
            while *s != 0 {
                Self::append_u16::<u16>(this, *s);
                s = s.add(1);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn append_string(this: *mut Self, s: basic_string_view<i8, CharTraitsI8>) {
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            for c in rt::values(s.begin().__i, s.end().__i) {
                Self::append_i8::<u8>(this, c);
            }
        } else {
            for c in rt::values(s.begin().__i, s.end().__i) {
                Self::append_i8::<u16>(this, c);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn current_part_can_fit(this: *mut Self, length: usize) -> bool {
        (*this).part_length.wrapping_sub((*this).current_index) > length
    }

    /// We make a rough estimate to find out if the current string can be
    /// serialized without allocating a new string part. The worst case length of
    /// an escaped character is 6. Shifting the remaining string length left by 3
    /// is a more pessimistic estimate, but faster to calculate.
    #[inline(always)]
    pub unsafe fn escaped_length_if_current_part_fits(this: *mut Self, length: usize) -> bool {
        if length > Self::MAX_PART_LENGTH {
            return false;
        }
        const { assert!(Self::MAX_PART_LENGTH <= (String::MAX_LENGTH >> 3) as usize) };
        // This shift will not overflow because length is already less than the
        // maximum part length.
        Self::current_part_can_fit(this, length << 3)
    }

    #[inline]
    pub unsafe fn append_string_by_copy(
        this: *mut Self,
        string: Tagged<String>,
        length: usize,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) {
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            if String::is_one_byte_representation_underneath(string) {
                copy_chars_u8_u8(
                    (*this).one_byte_ptr.add((*this).current_index),
                    String::get_char_vector(string.arrow(), no_gc).begin(),
                    length,
                );
            } else {
                Self::change_encoding(this);
                copy_chars_u16_u16(
                    (*this).two_byte_ptr.add((*this).current_index),
                    String::get_char_vector_u16(string.arrow(), no_gc).begin(),
                    length,
                );
            }
        } else if String::is_one_byte_representation_underneath(string) {
            copy_chars_u8_u16_2(
                (*this).two_byte_ptr.add((*this).current_index),
                String::get_char_vector(string.arrow(), no_gc).begin(),
                length,
            );
        } else {
            copy_chars_u16_u16(
                (*this).two_byte_ptr.add((*this).current_index),
                String::get_char_vector_u16(string.arrow(), no_gc).begin(),
                length,
            );
        }
        (*this).current_index = (*this).current_index.wrapping_add(length);
    }

    #[inline(never)]
    pub unsafe fn append_string_string(this: *mut Self, string_handle: Handle<String>) {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let string = string_handle.deref();
        let representation_ok = matches!((*this).encoding, StringEncoding::TWO_BYTE_ENCODING)
            || (String::is_flat(string.arrow()) && String::is_one_byte_representation_underneath(string));
        if representation_ok {
            let length = String::length(string.arrow()) as usize;
            while !Self::current_part_can_fit(this, length + 1) {
                Self::extend(this);
                if (*this).overflowed {
                    return;
                }
            }
            Self::append_string_by_copy(this, string, length, &raw const no_gc);
            return;
        }
        Self::serialize_string::<true>(this, string_handle);
    }

    #[inline(always)]
    pub unsafe fn serialize_heap_number(this: *mut Self, object: DirectHandle<HeapNumber>) -> JsonStringifierResult {
        Self::serialize_double(this, HeapNumber::value(object.arrow().arrow().arrow()))
    }

    #[inline(always)]
    pub unsafe fn indent(this: *mut Self) { (*this).indent = (*this).indent.wrapping_add(1); }

    #[inline(always)]
    pub unsafe fn unindent(this: *mut Self) { (*this).indent = (*this).indent.wrapping_sub(1); }

    /// The prefix and postfix count do NOT include the starting and
    /// closing lines of the error message.
    pub const CIRCULAR_ERROR_MESSAGE_PREFIX_COUNT: i32 = 2;

    pub const CIRCULAR_ERROR_MESSAGE_POSTFIX_COUNT: i32 = 1;

    pub const INITIAL_PART_LENGTH: usize = 2048;

    pub const MAX_PART_LENGTH: usize = 16 * 1024;

    pub const PART_LENGTH_GROWTH_FACTOR: usize = 2;

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate) }
}

impl rt::Destroy for JsonStringifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonStringifier) { JsonStringifier::destroy(this) }
}

pub const JSON_ESCAPE_TABLE_ENTRY_SIZE: i32 = 8;

/// Translation table to escape Latin1 characters.
/// Table entries start at a multiple of 8 and are null-terminated.
pub static JSON_ESCAPE_TABLE: rt::Const<*const i8> = rt::Const::new(b"\\u0000\0 \\u0001\0 \\u0002\0 \\u0003\0 \\u0004\0 \\u0005\0 \\u0006\0 \\u0007\0 \\b\0     \\t\0     \\n\0     \\u000b\0 \\f\0     \\r\0     \\u000e\0 \\u000f\0 \\u0010\0 \\u0011\0 \\u0012\0 \\u0013\0 \\u0014\0 \\u0015\0 \\u0016\0 \\u0017\0 \\u0018\0 \\u0019\0 \\u001a\0 \\u001b\0 \\u001c\0 \\u001d\0 \\u001e\0 \\u001f\0  \0      !\0      \\\"\0     #\0      $\0      %\0      &\0      '\0      (\0      )\0      *\0      +\0      ,\0      -\0      .\0      /\0      0\0      1\0      2\0      3\0      4\0      5\0      6\0      7\0      8\0      9\0      :\0      ;\0      <\0      =\0      >\0      ?\0      @\0      A\0      B\0      C\0      D\0      E\0      F\0      G\0      H\0      I\0      J\0      K\0      L\0      M\0      N\0      O\0      P\0      Q\0      R\0      S\0      T\0      U\0      V\0      W\0      X\0      Y\0      Z\0      [\0      \\\\\0     ]\0      ^\0      _\0      \0".as_ptr() as *const i8);

/// LINT.IfChange(StringDoesNotContainEscapeCharacters)
pub static JSON_DO_NOT_ESCAPE_FLAG_TABLE: rt::Const<[bool; 256]> = rt::Const::new([
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
    true, true, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
]);

pub trait DoNotEscape: Sized {
    unsafe fn do_not_escape(c: Self) -> bool;
}

#[inline]
pub unsafe fn do_not_escape(c: u8) -> bool {
    // https://tc39.es/ecma262/#table-json-single-character-escapes
    *(JSON_DO_NOT_ESCAPE_FLAG_TABLE.p() as *const bool).offset(c as isize)
}

impl DoNotEscape for u8 {
    #[inline(always)]
    unsafe fn do_not_escape(c: Self) -> bool { do_not_escape(c) }
}

#[inline]
pub unsafe fn do_not_escape_u16(c: u16) -> bool {
    // https://tc39.es/ecma262/#table-json-single-character-escapes
    (c >= 0x20 && c <= 0x21) || (c >= 0x23 && c != 0x5C && (c < 0xD800 || c > 0xDFFF))
}

impl DoNotEscape for u16 {
    #[inline(always)]
    unsafe fn do_not_escape(c: Self) -> bool { do_not_escape_u16(c) }
}

pub trait NeedsEscape<SrcChar>: Sized {
    unsafe fn needs_escape(input: Self) -> bool;
}

/// Checks if characters need escaping in a packed input.
#[inline]
pub unsafe fn needs_escape_u8(input: u32) -> bool {
    let mask_0x01: u32 = u32::MAX / u8::MAX as u32;
    let mask_0x20: u32 = u32::MAX / u8::MAX as u32 * 0x20;
    let mask_0x22: u32 = u32::MAX / u8::MAX as u32 * 0x22;
    let mask_0x5c: u32 = u32::MAX / u8::MAX as u32 * 0x5c;
    let mask_msb: u32 = (u32::MAX / u8::MAX as u32) << (size_of::<u8>() * BITS_PER_BYTE as usize - 1);
    // Escape control characters (< 0x20).
    let has_lt_0x20 = input.wrapping_sub(mask_0x20);
    // Escape double quotation mark (0x22).
    let has_0x22 = (input ^ mask_0x22).wrapping_sub(mask_0x01);
    // Escape backslash (0x5C).
    let has_0x5c = (input ^ mask_0x5c).wrapping_sub(mask_0x01);
    // Chars with MSB set don't match ASCII escape characters.
    let result_mask = !input & mask_msb;
    let result = (has_lt_0x20 | has_0x22 | has_0x5c) & result_mask;
    result != 0
}

#[inline]
pub unsafe fn needs_escape_u16(input: usize) -> bool {
    let mask_0x01: usize = usize::MAX / u16::MAX as usize;
    let mask_0x20: usize = usize::MAX / u16::MAX as usize * 0x20;
    let mask_0x22: usize = usize::MAX / u16::MAX as usize * 0x22;
    let mask_0x5c: usize = usize::MAX / u16::MAX as usize * 0x5c;
    let mask_msb: usize = (usize::MAX / u16::MAX as usize) << (size_of::<u16>() * BITS_PER_BYTE as usize - 1);
    // Escape control characters (< 0x20).
    let has_lt_0x20 = input.wrapping_sub(mask_0x20);
    // Escape double quotation mark (0x22).
    let has_0x22 = (input ^ mask_0x22).wrapping_sub(mask_0x01);
    // Escape backslash (0x5C).
    let has_0x5c = (input ^ mask_0x5c).wrapping_sub(mask_0x01);
    // Chars with MSB set don't match ASCII escape characters.
    let result_mask = !input & mask_msb;
    let mut result = (has_lt_0x20 | has_0x22 | has_0x5c) & result_mask;
    // Escape UTF-16 surrogates (0xD800 <= c <= 0xDFFF).
    let mask_0xd800: usize = usize::MAX / u16::MAX as usize * 0xd800;
    let mask_0xf800: usize = usize::MAX / u16::MAX as usize * 0xf800;
    let has_surrogate = ((input & mask_0xf800) ^ mask_0xd800).wrapping_sub(mask_0x01) & input & mask_msb;
    result |= has_surrogate;
    result != 0
}

impl NeedsEscape<u8> for u32 {
    #[inline(always)]
    unsafe fn needs_escape(input: Self) -> bool { needs_escape_u8(input) }
}

impl NeedsEscape<u16> for usize {
    #[inline(always)]
    unsafe fn needs_escape(input: Self) -> bool { needs_escape_u16(input) }
}

// LINT.ThenChange(/src/objects/string.cc:StringDoesNotContainEscapeCharacters)

pub unsafe fn do_not_escape_str(chars: *const u8, length: usize, no_gc: PerThreadAssertScopeEmpty<false>) -> bool {
    let mut no_escape = true;
    let mut i: usize = 0;
    while i.wrapping_add(size_of::<u32>() - 1) < length {
        let packed = read_unaligned_value::<u32>(chars.add(i) as usize);
        if needs_escape_u8(packed) {
            break;
        }
        i = i.wrapping_add(DO_NOT_ESCAPE_STRIDE);
    }
    while i < length {
        no_escape = no_escape && do_not_escape(*chars.add(i));
        i += 1;
    }
    no_escape
}

pub const DO_NOT_ESCAPE_STRIDE: usize = size_of::<u32>();

pub unsafe fn is_fast_key(key: Tagged<String>, no_gc: *const PerThreadAssertScopeEmpty<false>) -> bool {
    let mut length = String::length(key.arrow());
    let extra_length: i32 = 4; // optional comma + 2x double quote + colon
    if length.wrapping_add(extra_length as u32) > String::MAX_LENGTH {
        return false;
    }
    String::dispatch_to_specific_type::<OverloadIsFastKeyClosure, bool>(
        key.arrow(),
        &mut OverloadIsFastKeyClosure::new(
            IsFastKeyClosure_2 { no_gc, length: &raw mut length },
            IsFastKeyClosure_3 { length: &raw mut length, no_gc },
            IsFastKeyClosure { _empty: 0 },
        ),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFastKeyClosure_2 {
    pub no_gc: *const PerThreadAssertScopeEmpty<false>,
    pub length: *mut u32,
}

impl IsFastKeyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<SeqOneByteString>) -> bool {
        let chars = SeqOneByteString::get_chars(str_.arrow(), *(*this).no_gc) as *const u8;
        do_not_escape_str(chars, *(*this).length as usize, *(*this).no_gc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFastKeyClosure_3 {
    pub length: *mut u32,
    pub no_gc: *const PerThreadAssertScopeEmpty<false>,
}

impl IsFastKeyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<ExternalOneByteString>) -> bool {
        let chars = ExternalOneByteString::get_chars(str_.arrow());
        do_not_escape_str(chars, *(*this).length as usize, *(*this).no_gc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFastKeyClosure {
    pub _empty: u8,
}

impl IsFastKeyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<String>) -> bool { false }
}

pub unsafe fn can_fast_serialize_js_array(isolate: *mut Isolate, object: Tagged<JSArray>) -> bool {
    // If the no elements protector is intact, Array.prototype and
    // Object.prototype are guaranteed to not have elements in any native context.
    if !Protectors::is_no_elements_intact(isolate) {
        return false;
    }
    let map = HeapObject::map(object.arrow() as *const HeapObject);
    let native_context = Map::native_context(HeapObject::map(map.arrow() as *const HeapObject).arrow());
    let proto = Map::prototype(map.arrow()).base;
    Context::get_no_cell(native_context.arrow() as *mut Context, ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as i32)
        .base
        .eq(proto.base)
}

#[inline(always)]
pub unsafe fn can_fast_serialize_js_object(raw_object: Tagged<JSObject>, isolate: *mut Isolate) -> bool {
    if is_custom_elements_receiver_map(HeapObject::map(raw_object.arrow() as *const HeapObject)) {
        return false;
    }
    if !JSReceiver::has_fast_properties(raw_object.arrow() as *const JSReceiver) {
        return false;
    }
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let elements = JSObject::elements(raw_object.arrow());
    elements.base.base.eq(roots.empty_fixed_array().base.base.base)
        || elements.base.base.eq(roots.empty_slow_element_dictionary().base.base.base)
}

impl JsonStringifier {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).encoding = StringEncoding::ONE_BYTE_ENCODING;
        (*this).property_list = Handle::<FixedArray>::new();
        (*this).replacer_function = Handle::<JSReceiver>::new();
        (*this).gap = std::ptr::null_mut::<u16>();
        (*this).two_byte_ptr = std::ptr::null_mut::<u16>();
        (*this).indent = 0;
        (*this).part_length = Self::INITIAL_PART_LENGTH;
        (*this).current_index = 0;
        (*this).stack_nesting_level = 0;
        (*this).overflowed = false;
        (*this).need_stack = false;
        (*this).stack = VectorObjectHandlePairAllocator::new();
        SimplePropertyKeyCache::construct(&raw mut (*this).key_cache, isolate);
        (*this).one_byte_ptr = &raw mut (*this).one_byte_array as *mut u8;
        (*this).part_ptr = (*this).one_byte_ptr as *mut rt::c_void;
    }

    pub unsafe fn stringify(
        this: *mut Self,
        object: Handle<UnionHeapNumberBigInt>,
        replacer: Handle<UnionHeapNumberBigInt>,
        gap: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        if !Self::initialize_replacer(this, replacer) {
            check!(Isolate::has_exception((*this).isolate), c"isolate_->has_exception()");
            return MaybeDirectHandle::new();
        }
        if !is_undefined_object(gap.deref_object()) && !Self::initialize_gap(this, gap) {
            check!(Isolate::has_exception((*this).isolate), c"isolate_->has_exception()");
            return MaybeDirectHandle::new();
        }
        let mut result = Self::serialize_object(this, object);
        if matches!(result, JsonStringifierResult::NEED_STACK) {
            (*this).indent = 0;
            (*this).current_index = 0;
            result = Self::serialize_object(this, object);
        }
        if matches!(result, JsonStringifierResult::UNCHANGED) {
            return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
        }
        if matches!(result, JsonStringifierResult::SUCCESS) {
            if (*this).overflowed || (*this).current_index > String::MAX_LENGTH as usize {
                let isolate = (*this).isolate;
                Isolate::throw(
                    isolate,
                    Factory::new_invalid_string_length_error(Isolate::factory(isolate)).deref_object(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
                return MaybeDirectHandle::from_handle::<String>(
                    FactoryBase::<Factory>::new_string_from_one_byte(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        one_byte_vector_with_length((*this).one_byte_ptr as *const i8, (*this).current_index),
                        AllocationType::Young,
                    )
                    .to_handle_checked(),
                );
            } else {
                return MaybeDirectHandle::from_maybe_handle_2::<String>(Factory::new_string_from_two_byte(
                    Isolate::factory((*this).isolate),
                    ConstVector::<u16>::with_data((*this).two_byte_ptr, (*this).current_index),
                    AllocationType::Young,
                ));
            }
        }
        check!(Isolate::has_exception((*this).isolate), c"isolate_->has_exception()");
        MaybeDirectHandle::new()
    }

    pub unsafe fn initialize_replacer(this: *mut Self, replacer: Handle<UnionHeapNumberBigInt>) -> bool {
        let is_array = Object::is_array(DirectHandle::<Object>::from_handle_js_any(replacer));
        if is_array.is_nothing() {
            return false;
        }
        if Maybe::<bool>::from_just(&raw const is_array) {
            rt::scoped!(HandleScope, handle_scope = HandleScope::new((*this).isolate));
            let mut set = Factory::new_ordered_hash_set(Self::factory(this));
            let mut length_obj = DirectHandle::<Object>::new();
            if !Object::get_length_from_array_like(
                (*this).isolate,
                DirectHandle::<JSReceiver>::from_handle(cast::<
                    Handle<UnionHeapNumberBigInt>,
                    Handle<JSReceiver>,
                    JSReceiver,
                    UnionHeapNumberBigInt,
                >(replacer)),
            )
            .to(&raw mut length_obj)
            {
                return false;
            }
            let mut length: u32 = 0;
            if !Object::to_uint32(length_obj.deref_object(), &raw mut length) {
                length = MAX_UINT32;
            }
            let mut i: u32 = 0;
            while i < length {
                'next: {
                    let mut element = Handle::<Object>::new();
                    let mut key = Handle::<String>::new();
                    if !Object::get_element(
                        (*this).isolate,
                        DirectHandle::<UnionHeapNumberBigInt>::from_handle(replacer),
                        i,
                    )
                    .to(&raw mut element)
                    {
                        return false;
                    }
                    if is_number(element.deref_object()) || is_string(element.deref_object()) {
                        if !Object::to_string_object_handle((*this).isolate, element).to(&raw mut key) {
                            return false;
                        }
                    } else if is_js_primitive_wrapper(element.deref_object()) {
                        let value = DirectHandle::<Object>::with_object_object(
                            JSPrimitiveWrapper::value(
                                cast::<Handle<Object>, Handle<JSPrimitiveWrapper>, JSPrimitiveWrapper, Object>(element)
                                    .arrow()
                                    .arrow(),
                            )
                            .base,
                            (*this).isolate,
                        );
                        if is_number(value.deref_object()) || is_string(value.deref_object()) {
                            if !Object::to_string_object_handle((*this).isolate, element).to(&raw mut key) {
                                return false;
                            }
                        }
                    }
                    if key.base.is_null() {
                        break 'next;
                    }
                    // Object keys are internalized, so do it here.
                    key = Factory::internalize_string_string(Self::factory(this), key);
                    let set_candidate = OrderedHashSet::add_handle(
                        (*this).isolate,
                        set,
                        DirectHandle::<Object>::from_handle_string(key),
                    );
                    if !set_candidate.to_handle(&raw mut set) {
                        check!(Isolate::has_exception((*this).isolate), c"isolate_->has_exception()");
                        return false;
                    }
                }
                i += 1;
            }
            (*this).property_list =
                OrderedHashSet::convert_to_keys_array((*this).isolate, set, GetKeysConversion::KeepNumbers);
            (*this).property_list =
                HandleScope::close_and_escape::<FixedArray>(&raw mut handle_scope, (*this).property_list);
        } else if is_callable(replacer.deref_3().base) {
            (*this).replacer_function =
                cast::<Handle<UnionHeapNumberBigInt>, Handle<JSReceiver>, JSReceiver, UnionHeapNumberBigInt>(replacer);
        }
        true
    }

    pub unsafe fn initialize_gap(this: *mut Self, mut gap: Handle<Object>) -> bool {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        if is_js_primitive_wrapper(gap.deref_object()) {
            let value = DirectHandle::<Object>::with_object_object(
                JSPrimitiveWrapper::value(
                    cast::<Handle<Object>, Handle<JSPrimitiveWrapper>, JSPrimitiveWrapper, Object>(gap).arrow().arrow(),
                )
                .base,
                (*this).isolate,
            );
            if is_string(value.deref_object()) {
                if !Object::to_string_object_handle((*this).isolate, gap).to_object(&raw mut gap) {
                    return false;
                }
            } else if is_number(value.deref_object()) {
                if !Object::to_number_object_handle((*this).isolate, gap).to_object(&raw mut gap) {
                    return false;
                }
            }
        }
        if is_string(gap.deref_object()) {
            let gap_string = cast::<Handle<Object>, Handle<String>, String, Object>(gap);
            if String::length(gap_string.arrow().arrow()) > 0 {
                let gap_length = String::length(gap_string.arrow().arrow()).min(10);
                (*this).gap = new_array::<u16>(gap_length.wrapping_add(1) as usize);
                String::write_to_flat::<u16>(gap_string.deref(), (*this).gap, 0, gap_length);
                for i in 0..gap_length {
                    if *(*this).gap.offset(i as isize) as i32 > String::MAX_ONE_BYTE_CHAR_CODE {
                        Self::change_encoding(this);
                        break;
                    }
                }
                *(*this).gap.offset(gap_length as isize) = 0;
            }
        } else if is_number(gap.deref_object()) {
            let value: f64 = rt::min(Object::number_value_object(gap.deref_object()), 10.0f64);
            if value > 0.0 {
                let gap_length = double_to_uint32(value);
                (*this).gap = new_array::<u16>(gap_length.wrapping_add(1) as usize);
                for i in 0..gap_length {
                    *(*this).gap.offset(i as isize) = b' ' as u16;
                }
                *(*this).gap.offset(gap_length as isize) = 0;
            }
        }
        true
    }

    pub unsafe fn apply_to_json_function(
        this: *mut Self,
        mut object: Handle<UnionHeapNumberBigInt>,
        mut key: DirectHandle<Object>,
    ) -> MaybeHandle<UnionHeapNumberBigInt> {
        rt::scoped!(HandleScope, scope = HandleScope::new((*this).isolate));
        // Retrieve toJSON function. The LookupIterator automatically handles
        // the ToObject() equivalent ("GetRoot") if {object} is a BigInt.
        let mut fun = DirectHandle::<Object>::new();
        rt::local!(
            it = LookupIterator::construct(
                (*this).isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_handle(object),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::to_json_string::<Isolate>(Self::factory(this) as *mut FactoryBase<Factory>)
                ),
                LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
            )
        );
        if !Object::get_property(it, false).to_direct_handle(&raw mut fun) {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_callable(fun.deref_object()) {
            return MaybeHandle::from_handle::<UnionHeapNumberBigInt>(object);
        }
        // Call toJSON function.
        if is_smi_object(key.deref_object()) {
            key = DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::smi_to_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
                cast::<TaggedObject, TaggedSmi, Smi, Object>(key.deref_object()),
                NumberCacheMode::Both,
            ));
        }
        let mut args: [DirectHandle<Object>; 1] = [key];
        if !cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
            Execution::call(
                (*this).isolate,
                fun,
                DirectHandle::<Object>::from_handle_js_any(object),
                vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
            ),
        )
        .to(&raw mut object)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle::<UnionHeapNumberBigInt>(HandleScope::close_and_escape_js_any_handle(
            &raw mut scope,
            object,
        ))
    }

    pub unsafe fn apply_replacer_function(
        this: *mut Self,
        mut value: Handle<UnionHeapNumberBigInt>,
        mut key: DirectHandle<Object>,
        initial_holder: DirectHandle<Object>,
    ) -> MaybeHandle<UnionHeapNumberBigInt> {
        rt::scoped!(HandleScope, scope = HandleScope::new((*this).isolate));
        if is_smi_object(key.deref_object()) {
            key = DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::smi_to_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
                cast::<TaggedObject, TaggedSmi, Smi, Object>(key.deref_object()),
                NumberCacheMode::Both,
            ));
        }
        let mut args: [DirectHandle<Object>; 2] = [key, DirectHandle::<Object>::from_handle_js_any(value)];
        let holder = Self::current_holder(this, DirectHandle::<Object>::from_handle_js_any(value), initial_holder);
        if !cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
            Execution::call(
                (*this).isolate,
                DirectHandle::<Object>::from_handle_js_receiver((*this).replacer_function),
                DirectHandle::<Object>::from_direct_handle_js_receiver(holder),
                vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut args).to_object_direct_handle_vector(),
            ),
        )
        .to(&raw mut value)
        {
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle::<UnionHeapNumberBigInt>(HandleScope::close_and_escape_js_any_handle(
            &raw mut scope,
            value,
        ))
    }

    pub unsafe fn current_holder(
        this: *mut Self,
        value: DirectHandle<Object>,
        initial_holder: DirectHandle<Object>,
    ) -> DirectHandle<JSReceiver> {
        if VectorObjectHandlePairAllocator::empty(&raw const (*this).stack) {
            let holder = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
                Self::factory(this),
                DirectHandle::<JSFunction>::from_handle(Isolate::object_function((*this).isolate)),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::add_property(
                (*this).isolate,
                holder,
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
                initial_holder,
                NONE,
            );
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(holder)
        } else {
            DirectHandle::<JSReceiver>::with_object(
                cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(
                    (*VectorObjectHandlePairAllocator::back(&raw mut (*this).stack)).second.deref_object(),
                ),
                (*this).isolate,
            )
        }
    }

    pub unsafe fn stack_push(this: *mut Self, object: Handle<Object>, key: Handle<Object>) -> JsonStringifierResult {
        if !(*this).need_stack {
            (*this).stack_nesting_level = (*this).stack_nesting_level.wrapping_add(1);
            if (*this).stack_nesting_level > 10 {
                (*this).need_stack = true;
                return JsonStringifierResult::NEED_STACK;
            }
            return JsonStringifierResult::SUCCESS;
        }
        let check = StackLimitCheck::new((*this).isolate);
        if check.has_overflowed() {
            Isolate::stack_overflow((*this).isolate);
            return JsonStringifierResult::EXCEPTION;
        }
        let raw_obj = object.deref_object();
        let size = VectorObjectHandlePairAllocator::size(&raw const (*this).stack);
        for i in 0..size {
            if (*VectorObjectHandlePairAllocator::index(&raw mut (*this).stack, i))
                .second
                .deref_object()
                .base
                .eq(raw_obj.base)
            {
                let circle_description =
                    Self::construct_circular_structure_error_message(this, DirectHandle::<Object>::from_handle(key), i);
                let error = DirectHandle::<Object>::from_handle_js_object(Factory::new_type_error_with_args_string(
                    Self::factory(this),
                    MessageTemplate::CircularStructure,
                    circle_description,
                ));
                Isolate::throw((*this).isolate, error.deref_object(), std::ptr::null_mut::<MessageLocation>(), false);
                return JsonStringifierResult::EXCEPTION;
            }
        }
        VectorObjectHandlePairAllocator::emplace_back::<
            Handle<Object>,
            Handle<Object>,
            *mut Handle<Object>,
            *mut Handle<Object>,
        >(&raw mut (*this).stack, key, object);
        JsonStringifierResult::SUCCESS
    }

    pub unsafe fn stack_pop(this: *mut Self) {
        if !(*this).need_stack {
            (*this).stack_nesting_level = (*this).stack_nesting_level.wrapping_sub(1);
            return;
        }
        VectorObjectHandlePairAllocator::pop_back(&raw mut (*this).stack);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularStructureMessageBuilder {
    pub builder: IncrementalStringBuilder,
}

impl CircularStructureMessageBuilder {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        IncrementalStringBuilder::construct(&raw mut (*this).builder, isolate);
    }

    #[inline]
    pub unsafe fn append_start_line(this: *mut Self, start_object: DirectHandle<Object>) {
        IncrementalStringBuilder::append_c_string(&raw mut (*this).builder, *START_PREFIX.p());
        IncrementalStringBuilder::append_c_string_literal::<37, 37>(
            &raw mut (*this).builder,
            rt::literal(b"starting at object with constructor \0"),
        );
        Self::append_constructor_name(this, start_object);
    }

    #[inline]
    pub unsafe fn append_normal_line(this: *mut Self, key: DirectHandle<Object>, object: DirectHandle<Object>) {
        IncrementalStringBuilder::append_c_string(&raw mut (*this).builder, *LINE_PREFIX.p());
        Self::append_key(this, key);
        IncrementalStringBuilder::append_c_string_literal::<29, 29>(
            &raw mut (*this).builder,
            rt::literal(b" -> object with constructor \0"),
        );
        Self::append_constructor_name(this, object);
    }

    #[inline]
    pub unsafe fn append_closing_line(this: *mut Self, closing_key: DirectHandle<Object>) {
        IncrementalStringBuilder::append_c_string(&raw mut (*this).builder, *END_PREFIX.p());
        Self::append_key(this, closing_key);
        IncrementalStringBuilder::append_c_string_literal::<19, 19>(
            &raw mut (*this).builder,
            rt::literal(b" closes the circle\0"),
        );
    }

    #[inline]
    pub unsafe fn append_ellipsis(this: *mut Self) {
        IncrementalStringBuilder::append_c_string(&raw mut (*this).builder, *LINE_PREFIX.p());
        IncrementalStringBuilder::append_c_string_literal::<4, 4>(&raw mut (*this).builder, rt::literal(b"...\0"));
    }

    #[inline]
    pub unsafe fn finish(this: *mut Self) -> MaybeDirectHandle<String> {
        IncrementalStringBuilder::finish(&raw mut (*this).builder, ShouldThrow::ThrowOnError)
    }

    #[inline]
    pub unsafe fn append_constructor_name(this: *mut Self, object: DirectHandle<Object>) {
        IncrementalStringBuilder::append_character(&raw mut (*this).builder, 39);
        let constructor_name = JSReceiver::get_constructor_name(
            IncrementalStringBuilder::isolate(&raw mut (*this).builder),
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(object),
        );
        IncrementalStringBuilder::append_string_string(&raw mut (*this).builder, constructor_name);
        IncrementalStringBuilder::append_character(&raw mut (*this).builder, 39);
    }

    /// A key can either be a string, the empty string or a Smi.
    #[inline]
    pub unsafe fn append_key(this: *mut Self, key: DirectHandle<Object>) {
        if is_smi_object(key.deref_object()) {
            IncrementalStringBuilder::append_c_string_literal::<7, 7>(
                &raw mut (*this).builder,
                rt::literal(b"index \0"),
            );
            Self::append_smi(this, cast::<TaggedObject, TaggedSmi, Smi, Object>(key.deref_object()));
            return;
        }
        check!(is_string(key.deref_object()), c"IsString(*key)");
        let key_as_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(key);
        if String::length(key_as_string.arrow().arrow().arrow()) == 0 {
            IncrementalStringBuilder::append_c_string_literal::<12, 12>(
                &raw mut (*this).builder,
                rt::literal(b"<anonymous>\0"),
            );
        } else {
            IncrementalStringBuilder::append_c_string_literal::<11, 11>(
                &raw mut (*this).builder,
                rt::literal(b"property '\0"),
            );
            IncrementalStringBuilder::append_string_string(&raw mut (*this).builder, key_as_string);
            IncrementalStringBuilder::append_character(&raw mut (*this).builder, 39);
        }
    }

    #[inline]
    pub unsafe fn append_smi(this: *mut Self, smi: TaggedSmi) {
        const { assert!(Smi::MAX_VALUE <= i32::MAX) };
        const { assert!(Smi::MIN_VALUE as isize >= -2147483648) };
        // sizeof(string) includes \0.
        rt::local!(chars, [i8; (size_of::<[i8; 12]>() - 1) as u32 as usize]);
        let buffer = Vector::<i8>::with_data(chars as *mut i8, BUFFER_SIZE as usize);
        IncrementalStringBuilder::append_string(&raw mut (*this).builder, int_to_string_view(smi.value(), buffer));
    }
}

/// sizeof(string) includes \0.
pub const BUFFER_SIZE: u32 = (size_of::<[i8; 12]>() - 1) as u32;

pub static START_PREFIX: rt::Const<*const i8> = rt::Const::new(c"\n    --> ".as_ptr());

pub static END_PREFIX: rt::Const<*const i8> = rt::Const::new(c"\n    --- ".as_ptr());

pub static LINE_PREFIX: rt::Const<*const i8> = rt::Const::new(c"\n    |     ".as_ptr());

impl JsonStringifier {
    /// Uses the current stack to provide a detailed error message of
    /// the objects involved in the circular structure.
    pub unsafe fn construct_circular_structure_error_message(
        this: *mut Self,
        last_key: DirectHandle<Object>,
        start_index: usize,
    ) -> Handle<String> {
        rt::local!(builder = CircularStructureMessageBuilder::construct((*this).isolate));
        // We track the index to be printed next for better readability.
        let mut index = start_index;
        let stack_size = VectorObjectHandlePairAllocator::size(&raw const (*this).stack);
        let v = index;
        index = v.wrapping_add(1);
        CircularStructureMessageBuilder::append_start_line(
            builder,
            DirectHandle::<Object>::from_handle(
                (*VectorObjectHandlePairAllocator::index(&raw mut (*this).stack, v)).second,
            ),
        );
        // Append a maximum of CIRCULAR_ERROR_MESSAGE_PREFIX_COUNT normal lines.
        let prefix_end = stack_size.min(index.wrapping_add(Self::CIRCULAR_ERROR_MESSAGE_PREFIX_COUNT as usize));
        while index < prefix_end {
            CircularStructureMessageBuilder::append_normal_line(
                builder,
                DirectHandle::<Object>::from_handle(
                    (*VectorObjectHandlePairAllocator::index(&raw mut (*this).stack, index)).first,
                ),
                DirectHandle::<Object>::from_handle(
                    (*VectorObjectHandlePairAllocator::index(&raw mut (*this).stack, index)).second,
                ),
            );
            index = index.wrapping_add(1);
        }
        // If the circle consists of too many objects, we skip them and just
        // print an ellipsis.
        if stack_size > index.wrapping_add(Self::CIRCULAR_ERROR_MESSAGE_POSTFIX_COUNT as usize) {
            CircularStructureMessageBuilder::append_ellipsis(builder);
        }
        // Since we calculate the postfix lines from the back of the stack,
        // we have to ensure that lines are not printed twice.
        index = index.max(stack_size.wrapping_sub(Self::CIRCULAR_ERROR_MESSAGE_POSTFIX_COUNT as usize));
        while index < stack_size {
            CircularStructureMessageBuilder::append_normal_line(
                builder,
                DirectHandle::<Object>::from_handle(
                    (*VectorObjectHandlePairAllocator::index(&raw mut (*this).stack, index)).first,
                ),
                DirectHandle::<Object>::from_handle(
                    (*VectorObjectHandlePairAllocator::index(&raw mut (*this).stack, index)).second,
                ),
            );
            index = index.wrapping_add(1);
        }
        CircularStructureMessageBuilder::append_closing_line(builder, last_key);
        let mut result = Handle::<String>::new();
        if !indirect_handle(CircularStructureMessageBuilder::finish(builder), (*this).isolate).to(&raw mut result) {
            return Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
        }
        result
    }
}

pub unsafe fn may_have_interesting_properties(isolate: *mut Isolate, object: Tagged<JSReceiver>) -> bool {
    {
        rt::local!(
            iter = PrototypeIterator::construct_tagged(
                isolate,
                object,
                WhereToStart::StartAtReceiver,
                WhereToEnd::END_AT_NULL
            )
        );
        while !PrototypeIterator::is_at_end(iter) {
            if Map::may_have_interesting_properties(
                HeapObject::map(
                    PrototypeIterator::get_current::<TaggedJSPrototype, Union<JSReceiver, Null>>(iter).base.arrow(),
                )
                .arrow(),
            ) {
                return true;
            }
            PrototypeIterator::advance(iter);
        }
    }
    false
}

impl JsonStringifier {
    pub unsafe fn serialize__no_deferred_string_key(
        this: *mut Self,
        mut object: Handle<UnionHeapNumberBigInt>,
        comma: bool,
        key: Handle<Object>,
    ) -> JsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate);
        if StackLimitCheck::interrupt_requested(&raw mut interrupt_check, InterruptLevel::AnyEffect)
            && is_exception_hole_object(StackGuard::handle_interrupts(
                Isolate::stack_guard((*this).isolate),
                InterruptLevel::AnyEffect,
            ))
        {
            return JsonStringifierResult::EXCEPTION;
        }
        let initial_value = DirectHandle::<UnionHeapNumberBigInt>::from_handle(object);
        if !is_smi_object(object.deref_3().base) {
            let instance_type = Map::instance_type(
                HeapObject::map(
                    cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        TaggedHeapObject,
                        HeapObject,
                        UnionHeapNumberBigInt,
                    >(object.deref_3())
                    .arrow(),
                )
                .arrow(),
            );
            if (is_js_receiver(instance_type)
                && may_have_interesting_properties(
                    (*this).isolate,
                    cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        Tagged<JSReceiver>,
                        JSReceiver,
                        UnionHeapNumberBigInt,
                    >(object.deref_3()),
                ))
                || is_bigint(instance_type)
            {
                if !(*this).need_stack && (*this).stack_nesting_level > 0 {
                    (*this).need_stack = true;
                    return JsonStringifierResult::NEED_STACK;
                }
                (*this).need_stack = true;
                if !Self::apply_to_json_function(this, object, DirectHandle::<Object>::from_handle(key))
                    .to(&raw mut object)
                {
                    return JsonStringifierResult::EXCEPTION;
                }
            }
        }
        if !(*this).replacer_function.base.is_null() {
            (*this).need_stack = true;
            if !Self::apply_replacer_function(
                this,
                object,
                DirectHandle::<Object>::from_handle(key),
                DirectHandle::<Object>::from_direct_handle_js_any(initial_value),
            )
            .to(&raw mut object)
            {
                return JsonStringifierResult::EXCEPTION;
            }
        }
        if is_smi_object(object.deref_3().base) {
            return Self::serialize_smi(
                this,
                cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, TaggedSmi, Smi, UnionHeapNumberBigInt>(
                    object.deref_3(),
                ),
            );
        }
        let instance_type = Map::instance_type(
            HeapObject::map(
                cast::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    TaggedHeapObject,
                    HeapObject,
                    UnionHeapNumberBigInt,
                >(object.deref_3())
                .arrow(),
            )
            .arrow(),
        );
        match instance_type {
            instance_types::HEAP_NUMBER_TYPE => Self::serialize_heap_number(
                this,
                DirectHandle::<HeapNumber>::from_handle(cast::<
                    Handle<UnionHeapNumberBigInt>,
                    Handle<HeapNumber>,
                    HeapNumber,
                    UnionHeapNumberBigInt,
                >(object)),
            ),
            instance_types::BIGINT_TYPE => {
                Isolate::throw(
                    (*this).isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Self::factory(this), MessageTemplate::BigIntSerializeJSON)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                JsonStringifierResult::EXCEPTION
            }
            instance_types::ODDBALL_TYPE => {
                match Oddball::kind(
                    cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        Tagged<Oddball>,
                        Oddball,
                        UnionHeapNumberBigInt,
                    >(object.deref_3())
                    .arrow(),
                ) {
                    Oddball::FALSE => {
                        Self::append_c_string_literal::<6>(this, rt::literal(b"false\0"));
                        JsonStringifierResult::SUCCESS
                    }
                    Oddball::TRUE => {
                        Self::append_c_string_literal::<5>(this, rt::literal(b"true\0"));
                        JsonStringifierResult::SUCCESS
                    }
                    Oddball::NULL => {
                        Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                        JsonStringifierResult::SUCCESS
                    }
                    _ => JsonStringifierResult::UNCHANGED,
                }
            }
            instance_types::JS_ARRAY_TYPE => Self::serialize_js_array(
                this,
                cast::<Handle<UnionHeapNumberBigInt>, Handle<JSArray>, JSArray, UnionHeapNumberBigInt>(object),
                key,
            ),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                if !(*this).need_stack {
                    (*this).need_stack = true;
                    return JsonStringifierResult::NEED_STACK;
                }
                Self::serialize_js_primitive_wrapper(
                    this,
                    cast::<
                        Handle<UnionHeapNumberBigInt>,
                        Handle<JSPrimitiveWrapper>,
                        JSPrimitiveWrapper,
                        UnionHeapNumberBigInt,
                    >(object),
                    key,
                )
            }
            instance_types::SYMBOL_TYPE => JsonStringifierResult::UNCHANGED,
            instance_types::JS_RAW_JSON_TYPE => {
                let raw_json_obj = DirectHandle::<JSRawJson>::from_handle(cast::<
                    Handle<UnionHeapNumberBigInt>,
                    Handle<JSRawJson>,
                    JSRawJson,
                    UnionHeapNumberBigInt,
                >(object));
                let raw_json: Handle<String> =
                    if JSRawJson::has_initial_layout(raw_json_obj.arrow().arrow().arrow(), (*this).isolate) {
                        // Fast path: the object returned by JSON.rawJSON has its initial map
                        // intact.
                        cast::<Handle<Object>, Handle<String>, String, Object>(handle::<TaggedObject, Object>(
                            JSObject::in_object_property_at_offset(
                                raw_json_obj.arrow().arrow().arrow() as *mut JSObject,
                                size_of::<JSRawJson>() as i32,
                            ),
                            (*this).isolate,
                        ))
                    } else {
                        // Slow path: perform a property get for "rawJSON". Because raw JSON
                        // objects are created frozen, it is still guaranteed that there will
                        // be a property named "rawJSON" that is a String. Their initial maps
                        // only change due to VM-internal operations like being optimized for
                        // being used as a prototype.
                        cast::<Handle<Object>, Handle<String>, String, Object>(
                            JSReceiver::get_property(
                                (*this).isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_raw_json(raw_json_obj),
                                DirectHandle::<Name>::from_handle_internalized_string(
                                    FactoryBase::<Factory>::raw_json_string::<Isolate>(
                                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            )
                            .to_handle_checked(),
                        )
                    };
                Self::append_string_string(this, raw_json);
                JsonStringifierResult::SUCCESS
            }
            instance_types::HOLE_TYPE => unreachable!(),
            instance_types::WASM_STRUCT_TYPE
            | instance_types::WASM_CUSTOM_MAP_TYPE
            | instance_types::WASM_ARRAY_TYPE => JsonStringifierResult::UNCHANGED,
            _ => {
                if instance_type::is_string(instance_type) {
                    Self::serialize_string::<false>(
                        this,
                        cast::<Handle<UnionHeapNumberBigInt>, Handle<String>, String, UnionHeapNumberBigInt>(object),
                    );
                    JsonStringifierResult::SUCCESS
                } else {
                    // Make sure that we have a JSReceiver before we cast it to one.
                    // If we ever leak an internal object that is not a JSReceiver it could
                    // end up here and lead to a type confusion.
                    check!(heap_object::is_js_receiver(object.deref_3().base), c"IsJSReceiver(*object)");
                    if is_callable_heap_object(cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        TaggedHeapObject,
                        HeapObject,
                        UnionHeapNumberBigInt,
                    >(object.deref_3()))
                    {
                        return JsonStringifierResult::UNCHANGED;
                    }
                    // Go to slow path for global proxy and objects requiring access checks.
                    if is_js_proxy(instance_type) {
                        return Self::serialize_js_proxy(
                            this,
                            cast::<Handle<UnionHeapNumberBigInt>, Handle<JSProxy>, JSProxy, UnionHeapNumberBigInt>(
                                object,
                            ),
                            key,
                        );
                    }
                    // WASM_{STRUCT,ARRAY}_TYPE are handled in `case:` blocks above.
                    Self::serialize_js_object(
                        this,
                        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSObject>, JSObject, UnionHeapNumberBigInt>(
                            object,
                        ),
                        key,
                    )
                }
            }
        }
    }

    pub unsafe fn serialize__deferred_string_key(
        this: *mut Self,
        mut object: Handle<UnionHeapNumberBigInt>,
        comma: bool,
        key: Handle<Object>,
    ) -> JsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate);
        if StackLimitCheck::interrupt_requested(&raw mut interrupt_check, InterruptLevel::AnyEffect)
            && is_exception_hole_object(StackGuard::handle_interrupts(
                Isolate::stack_guard((*this).isolate),
                InterruptLevel::AnyEffect,
            ))
        {
            return JsonStringifierResult::EXCEPTION;
        }
        let initial_value = DirectHandle::<UnionHeapNumberBigInt>::from_handle(object);
        if !is_smi_object(object.deref_3().base) {
            let instance_type = Map::instance_type(
                HeapObject::map(
                    cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        TaggedHeapObject,
                        HeapObject,
                        UnionHeapNumberBigInt,
                    >(object.deref_3())
                    .arrow(),
                )
                .arrow(),
            );
            if (is_js_receiver(instance_type)
                && may_have_interesting_properties(
                    (*this).isolate,
                    cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        Tagged<JSReceiver>,
                        JSReceiver,
                        UnionHeapNumberBigInt,
                    >(object.deref_3()),
                ))
                || is_bigint(instance_type)
            {
                if !(*this).need_stack && (*this).stack_nesting_level > 0 {
                    (*this).need_stack = true;
                    return JsonStringifierResult::NEED_STACK;
                }
                (*this).need_stack = true;
                if !Self::apply_to_json_function(this, object, DirectHandle::<Object>::from_handle(key))
                    .to(&raw mut object)
                {
                    return JsonStringifierResult::EXCEPTION;
                }
            }
        }
        if !(*this).replacer_function.base.is_null() {
            (*this).need_stack = true;
            if !Self::apply_replacer_function(
                this,
                object,
                DirectHandle::<Object>::from_handle(key),
                DirectHandle::<Object>::from_direct_handle_js_any(initial_value),
            )
            .to(&raw mut object)
            {
                return JsonStringifierResult::EXCEPTION;
            }
        }
        if is_smi_object(object.deref_3().base) {
            Self::serialize_deferred_key(this, comma, key);
            return Self::serialize_smi(
                this,
                cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, TaggedSmi, Smi, UnionHeapNumberBigInt>(
                    object.deref_3(),
                ),
            );
        }
        let instance_type = Map::instance_type(
            HeapObject::map(
                cast::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    TaggedHeapObject,
                    HeapObject,
                    UnionHeapNumberBigInt,
                >(object.deref_3())
                .arrow(),
            )
            .arrow(),
        );
        match instance_type {
            instance_types::HEAP_NUMBER_TYPE => {
                Self::serialize_deferred_key(this, comma, key);
                Self::serialize_heap_number(
                    this,
                    DirectHandle::<HeapNumber>::from_handle(cast::<
                        Handle<UnionHeapNumberBigInt>,
                        Handle<HeapNumber>,
                        HeapNumber,
                        UnionHeapNumberBigInt,
                    >(object)),
                )
            }
            instance_types::BIGINT_TYPE => {
                Isolate::throw(
                    (*this).isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(Self::factory(this), MessageTemplate::BigIntSerializeJSON)
                            .deref()
                            .base
                            .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                JsonStringifierResult::EXCEPTION
            }
            instance_types::ODDBALL_TYPE => {
                match Oddball::kind(
                    cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        Tagged<Oddball>,
                        Oddball,
                        UnionHeapNumberBigInt,
                    >(object.deref_3())
                    .arrow(),
                ) {
                    Oddball::FALSE => {
                        Self::serialize_deferred_key(this, comma, key);
                        Self::append_c_string_literal::<6>(this, rt::literal(b"false\0"));
                        JsonStringifierResult::SUCCESS
                    }
                    Oddball::TRUE => {
                        Self::serialize_deferred_key(this, comma, key);
                        Self::append_c_string_literal::<5>(this, rt::literal(b"true\0"));
                        JsonStringifierResult::SUCCESS
                    }
                    Oddball::NULL => {
                        Self::serialize_deferred_key(this, comma, key);
                        Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                        JsonStringifierResult::SUCCESS
                    }
                    _ => JsonStringifierResult::UNCHANGED,
                }
            }
            instance_types::JS_ARRAY_TYPE => {
                Self::serialize_deferred_key(this, comma, key);
                Self::serialize_js_array(
                    this,
                    cast::<Handle<UnionHeapNumberBigInt>, Handle<JSArray>, JSArray, UnionHeapNumberBigInt>(object),
                    key,
                )
            }
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                if !(*this).need_stack {
                    (*this).need_stack = true;
                    return JsonStringifierResult::NEED_STACK;
                }
                Self::serialize_deferred_key(this, comma, key);
                Self::serialize_js_primitive_wrapper(
                    this,
                    cast::<
                        Handle<UnionHeapNumberBigInt>,
                        Handle<JSPrimitiveWrapper>,
                        JSPrimitiveWrapper,
                        UnionHeapNumberBigInt,
                    >(object),
                    key,
                )
            }
            instance_types::SYMBOL_TYPE => JsonStringifierResult::UNCHANGED,
            instance_types::JS_RAW_JSON_TYPE => {
                Self::serialize_deferred_key(this, comma, key);
                let raw_json_obj = DirectHandle::<JSRawJson>::from_handle(cast::<
                    Handle<UnionHeapNumberBigInt>,
                    Handle<JSRawJson>,
                    JSRawJson,
                    UnionHeapNumberBigInt,
                >(object));
                let raw_json: Handle<String> =
                    if JSRawJson::has_initial_layout(raw_json_obj.arrow().arrow().arrow(), (*this).isolate) {
                        // Fast path: the object returned by JSON.rawJSON has its initial map
                        // intact.
                        cast::<Handle<Object>, Handle<String>, String, Object>(handle::<TaggedObject, Object>(
                            JSObject::in_object_property_at_offset(
                                raw_json_obj.arrow().arrow().arrow() as *mut JSObject,
                                size_of::<JSRawJson>() as i32,
                            ),
                            (*this).isolate,
                        ))
                    } else {
                        // Slow path: perform a property get for "rawJSON". Because raw JSON
                        // objects are created frozen, it is still guaranteed that there will
                        // be a property named "rawJSON" that is a String. Their initial maps
                        // only change due to VM-internal operations like being optimized for
                        // being used as a prototype.
                        cast::<Handle<Object>, Handle<String>, String, Object>(
                            JSReceiver::get_property(
                                (*this).isolate,
                                DirectHandle::<JSReceiver>::from_direct_handle_js_raw_json(raw_json_obj),
                                DirectHandle::<Name>::from_handle_internalized_string(
                                    FactoryBase::<Factory>::raw_json_string::<Isolate>(
                                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                    ),
                                ),
                            )
                            .to_handle_checked(),
                        )
                    };
                Self::append_string_string(this, raw_json);
                JsonStringifierResult::SUCCESS
            }
            instance_types::HOLE_TYPE => unreachable!(),
            instance_types::WASM_STRUCT_TYPE
            | instance_types::WASM_CUSTOM_MAP_TYPE
            | instance_types::WASM_ARRAY_TYPE => JsonStringifierResult::UNCHANGED,
            _ => {
                if instance_type::is_string(instance_type) {
                    Self::serialize_deferred_key(this, comma, key);
                    Self::serialize_string::<false>(
                        this,
                        cast::<Handle<UnionHeapNumberBigInt>, Handle<String>, String, UnionHeapNumberBigInt>(object),
                    );
                    JsonStringifierResult::SUCCESS
                } else {
                    // Make sure that we have a JSReceiver before we cast it to one.
                    // If we ever leak an internal object that is not a JSReceiver it could
                    // end up here and lead to a type confusion.
                    check!(heap_object::is_js_receiver(object.deref_3().base), c"IsJSReceiver(*object)");
                    if is_callable_heap_object(cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        TaggedHeapObject,
                        HeapObject,
                        UnionHeapNumberBigInt,
                    >(object.deref_3()))
                    {
                        return JsonStringifierResult::UNCHANGED;
                    }
                    // Go to slow path for global proxy and objects requiring access checks.
                    Self::serialize_deferred_key(this, comma, key);
                    if is_js_proxy(instance_type) {
                        return Self::serialize_js_proxy(
                            this,
                            cast::<Handle<UnionHeapNumberBigInt>, Handle<JSProxy>, JSProxy, UnionHeapNumberBigInt>(
                                object,
                            ),
                            key,
                        );
                    }
                    // WASM_{STRUCT,ARRAY}_TYPE are handled in `case:` blocks above.
                    Self::serialize_js_object(
                        this,
                        cast::<Handle<UnionHeapNumberBigInt>, Handle<JSObject>, JSObject, UnionHeapNumberBigInt>(
                            object,
                        ),
                        key,
                    )
                }
            }
        }
    }

    pub unsafe fn serialize_js_primitive_wrapper(
        this: *mut Self,
        object: Handle<JSPrimitiveWrapper>,
        key: Handle<Object>,
    ) -> JsonStringifierResult {
        let raw = JSPrimitiveWrapper::value(object.arrow().arrow()).base;
        if is_string(raw) {
            let mut value = Handle::<Object>::new();
            if !Object::to_string::<JSPrimitiveWrapper>((*this).isolate, object).to_object(&raw mut value) {
                return JsonStringifierResult::EXCEPTION;
            }
            Self::serialize_string::<false>(this, cast::<Handle<Object>, Handle<String>, String, Object>(value));
        } else if is_number(raw) {
            let mut value = DirectHandle::<Object>::new();
            if !Object::to_number_js_primitive_wrapper((*this).isolate, object)
                .to_direct_handle_2::<Object>(&raw mut value)
            {
                return JsonStringifierResult::EXCEPTION;
            }
            if is_smi_object(value.deref_object()) {
                return Self::serialize_smi(this, cast::<TaggedObject, TaggedSmi, Smi, Object>(value.deref_object()));
            }
            Self::serialize_heap_number(
                this,
                cast::<DirectHandle<Object>, DirectHandle<HeapNumber>, HeapNumber, Object>(value),
            );
        } else if heap_object::is_bigint(raw) {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Self::factory(this), MessageTemplate::BigIntSerializeJSON)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return JsonStringifierResult::EXCEPTION;
        } else if is_boolean(raw) {
            if is_true_object(raw) {
                Self::append_c_string_literal::<5>(this, rt::literal(b"true\0"));
            } else {
                Self::append_c_string_literal::<6>(this, rt::literal(b"false\0"));
            }
        } else {
            // ES6 24.3.2.1 step 10.c, serialize as an ordinary JSObject.
            return Self::serialize_js_object(this, Handle::<JSObject>::from_handle::<JSPrimitiveWrapper>(object), key);
        }
        JsonStringifierResult::SUCCESS
    }

    pub unsafe fn serialize_smi(this: *mut Self, object: TaggedSmi) -> JsonStringifierResult {
        const { assert!(Smi::MAX_VALUE <= i32::MAX) };
        const { assert!(Smi::MIN_VALUE as isize >= -2147483648) };
        // sizeof(string) includes \0.
        rt::local!(chars, [i8; (size_of::<[i8; 12]>() - 1) as u32 as usize]);
        let buffer = Vector::<i8>::with_data(chars as *mut i8, SERIALIZE_SMI_BUFFER_SIZE as usize);
        Self::append_string(this, int_to_string_view(object.value(), buffer));
        JsonStringifierResult::SUCCESS
    }
}

/// sizeof(string) includes \0.
pub const SERIALIZE_SMI_BUFFER_SIZE: u32 = (size_of::<[i8; 12]>() - 1) as u32;

impl JsonStringifier {
    pub unsafe fn serialize_double(this: *mut Self, number: f64) -> JsonStringifierResult {
        if isinf_f64(number) || isnan_f64(number) {
            Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
            return JsonStringifierResult::SUCCESS;
        }
        rt::local!(chars, [i8; 100]);
        let buffer = Vector::<i8>::with_data(chars as *mut i8, SERIALIZE_DOUBLE_BUFFER_SIZE as usize);
        let str_ = double_to_string_view(number, buffer);
        Self::append_string(this, str_);
        JsonStringifierResult::SUCCESS
    }
}

pub const SERIALIZE_DOUBLE_BUFFER_SIZE: u32 = 100;

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn serialize_js_array(
        this: *mut Self,
        object: Handle<JSArray>,
        key: Handle<Object>,
    ) -> JsonStringifierResult {
        let mut length: u32 = 0;
        check!(
            Object::to_array_length(JSArray::length(object.arrow().arrow()).base, &raw mut length),
            c"Object::ToArrayLength(object->length(), &length)"
        );
        if length == 0 {
            Self::append_c_string_literal::<3>(this, rt::literal(b"[]\0"));
            return JsonStringifierResult::SUCCESS;
        }
        let stack_push = Self::stack_push(this, Handle::<Object>::from_handle::<JSArray>(object), key);
        if !matches!(stack_push, JsonStringifierResult::SUCCESS) {
            return stack_push;
        }
        Self::append_character(this, b'[');
        Self::indent(this);
        let mut slow_path_index: u32 = 0;
        let mut result = JsonStringifierResult::UNCHANGED;
        if (*this).replacer_function.base.is_null() {
            match JSObject::get_elements_kind(object.arrow().arrow() as *const JSObject) {
                ElementsKind::PACKED_SMI_ELEMENTS => {
                    result = Self::serialize_fixed_array_with_interrupt_check_2::<
                        FixedArray,
                        { ElementsKind::PACKED_SMI_ELEMENTS as u8 },
                    >(
                        this, DirectHandle::<JSArray>::from_handle(object), length, &raw mut slow_path_index
                    );
                }
                ElementsKind::HOLEY_SMI_ELEMENTS => {
                    result = Self::serialize_fixed_array_with_interrupt_check::<
                        FixedArray,
                        { ElementsKind::HOLEY_SMI_ELEMENTS as u8 },
                    >(
                        this, DirectHandle::<JSArray>::from_handle(object), length, &raw mut slow_path_index
                    );
                }
                ElementsKind::PACKED_ELEMENTS => {
                    result = Self::serialize_fixed_array_with_possible_transitions_packed_elements(
                        this,
                        DirectHandle::<JSArray>::from_handle(object),
                        length,
                        &raw mut slow_path_index,
                    );
                }
                ElementsKind::HOLEY_ELEMENTS => {
                    result = Self::serialize_fixed_array_with_possible_transitions_holey_elements(
                        this,
                        DirectHandle::<JSArray>::from_handle(object),
                        length,
                        &raw mut slow_path_index,
                    );
                }
                ElementsKind::PACKED_DOUBLE_ELEMENTS => {
                    result = Self::serialize_fixed_array_with_interrupt_check_2::<
                        FixedDoubleArray,
                        { ElementsKind::PACKED_DOUBLE_ELEMENTS as u8 },
                    >(
                        this, DirectHandle::<JSArray>::from_handle(object), length, &raw mut slow_path_index
                    );
                }
                ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                    result = Self::serialize_fixed_array_with_interrupt_check::<
                        FixedDoubleArray,
                        { ElementsKind::HOLEY_DOUBLE_ELEMENTS as u8 },
                    >(
                        this, DirectHandle::<JSArray>::from_handle(object), length, &raw mut slow_path_index
                    );
                }
                _ => {}
            }
        }
        if matches!(result, JsonStringifierResult::UNCHANGED) {
            // Slow path for non-fast elements and fall-back in edge cases.
            result = Self::serialize_array_like_slow(
                this,
                DirectHandle::<JSReceiver>::from_handle_js_array(object),
                slow_path_index,
                length,
            );
        }
        if !matches!(result, JsonStringifierResult::SUCCESS) {
            return result;
        }
        Self::unindent(this);
        Self::new_line(this);
        Self::append_character(this, b']');
        Self::stack_pop(this);
        JsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_with_possible_transitions_holey_elements(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: *mut u32,
    ) -> JsonStringifierResult {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        let old_length = DirectHandle::<Object>::with_object_object(
            JSArray::length(array.arrow().arrow().arrow()).base,
            (*this).isolate,
        );
        let is_holey = true;
        let mut should_check_treat_hole_as_undefined = true;
        for i in 0..length {
            if JSArray::length(array.arrow().arrow().arrow()).base.base.ne(old_length.deref_object().base)
                || !matches!(
                    JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject),
                    ElementsKind::HOLEY_ELEMENTS
                )
            {
                // Array was modified during serialize_element.
                *slow_path_index = i;
                return JsonStringifierResult::UNCHANGED;
            }
            let current_element = <TaggedArrayBase<FixedArray, Object>>::get(
                cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                    array.arrow().arrow().arrow() as *const JSObject,
                ))
                .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            );
            if is_holey && is_the_hole_object(current_element) {
                if should_check_treat_hole_as_undefined {
                    if !can_fast_serialize_js_array((*this).isolate, array.deref()) {
                        *slow_path_index = i;
                        return JsonStringifierResult::UNCHANGED;
                    }
                    should_check_treat_hole_as_undefined = false;
                }
                Self::separator(this, i == 0);
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
            } else {
                Self::separator(this, i == 0);
                let result = Self::serialize_element(
                    this,
                    (*this).isolate,
                    handle::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt>(
                        cast::<
                            TaggedObject,
                            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                            UnionHeapNumberBigInt,
                            Object,
                        >(current_element),
                        (*this).isolate,
                    ),
                    i as i32,
                );
                if matches!(result, JsonStringifierResult::UNCHANGED) {
                    Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                } else if !matches!(result, JsonStringifierResult::SUCCESS) {
                    return result;
                }
                should_check_treat_hole_as_undefined = true;
            }
        }
        JsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_with_possible_transitions_packed_elements(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: *mut u32,
    ) -> JsonStringifierResult {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        let old_length = DirectHandle::<Object>::with_object_object(
            JSArray::length(array.arrow().arrow().arrow()).base,
            (*this).isolate,
        );
        let is_holey = false;
        let mut should_check_treat_hole_as_undefined = true;
        for i in 0..length {
            if JSArray::length(array.arrow().arrow().arrow()).base.base.ne(old_length.deref_object().base)
                || !matches!(
                    JSObject::get_elements_kind(array.arrow().arrow().arrow() as *const JSObject),
                    ElementsKind::PACKED_ELEMENTS
                )
            {
                // Array was modified during serialize_element.
                *slow_path_index = i;
                return JsonStringifierResult::UNCHANGED;
            }
            let current_element = <TaggedArrayBase<FixedArray, Object>>::get(
                cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(JSObject::elements(
                    array.arrow().arrow().arrow() as *const JSObject,
                ))
                .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            );
            if is_holey && is_the_hole_object(current_element) {
                if should_check_treat_hole_as_undefined {
                    if !can_fast_serialize_js_array((*this).isolate, array.deref()) {
                        *slow_path_index = i;
                        return JsonStringifierResult::UNCHANGED;
                    }
                    should_check_treat_hole_as_undefined = false;
                }
                Self::separator(this, i == 0);
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
            } else {
                Self::separator(this, i == 0);
                let result = Self::serialize_element(
                    this,
                    (*this).isolate,
                    handle::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt>(
                        cast::<
                            TaggedObject,
                            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                            UnionHeapNumberBigInt,
                            Object,
                        >(current_element),
                        (*this).isolate,
                    ),
                    i as i32,
                );
                if matches!(result, JsonStringifierResult::UNCHANGED) {
                    Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                } else if !matches!(result, JsonStringifierResult::SUCCESS) {
                    return result;
                }
            }
        }
        JsonStringifierResult::SUCCESS
    }
}

pub trait SerializeFixedArrayElement_2<T, const KIND: u8>: Sized {
    unsafe fn serialize_fixed_array_element(
        this: *mut JsonStringifier,
        elements: Tagged<T>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult;
}

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_holey_double_elements(
        this: *mut Self,
        elements: Tagged<FixedDoubleArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        if FixedDoubleArray::is_the_hole_isolate(elements.arrow(), (*this).isolate, i) {
            if bailout_on_hole {
                return JsonStringifierResult::UNCHANGED;
            }
            Self::separator(this, i == 0);
            Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
            return JsonStringifierResult::SUCCESS;
        }
        Self::separator(this, i == 0);
        Self::serialize_double(this, FixedDoubleArray::get_scalar(elements.arrow(), i));
        JsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_holey_smi_elements(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        if FixedArray::is_the_hole(elements.arrow(), (*this).isolate, i) {
            if bailout_on_hole {
                return JsonStringifierResult::UNCHANGED;
            }
            Self::separator(this, i == 0);
            Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
            return JsonStringifierResult::SUCCESS;
        }
        Self::separator(this, i == 0);
        Self::serialize_smi(
            this,
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )),
        );
        JsonStringifierResult::SUCCESS
    }
}

pub trait SerializeFixedArrayElement_3<T, const KIND: u8>: Sized {
    unsafe fn serialize_fixed_array_element(
        this: *mut JsonStringifier,
        elements: Tagged<T>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult;
}

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_packed_double_elements(
        this: *mut Self,
        elements: Tagged<FixedDoubleArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        Self::separator(this, i == 0);
        Self::serialize_double(this, FixedDoubleArray::get_scalar(elements.arrow(), i));
        JsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_packed_smi_elements(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        Self::separator(this, i == 0);
        Self::serialize_smi(
            this,
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )),
        );
        JsonStringifierResult::SUCCESS
    }
}

impl SerializeFixedArrayElement_2<FixedDoubleArray, { ElementsKind::HOLEY_DOUBLE_ELEMENTS as u8 }> for JsonStringifier {
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedDoubleArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        JsonStringifier::serialize_fixed_array_element_holey_double_elements(this, elements, i, array, bailout_on_hole)
    }
}

impl SerializeFixedArrayElement_2<FixedArray, { ElementsKind::HOLEY_SMI_ELEMENTS as u8 }> for JsonStringifier {
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        JsonStringifier::serialize_fixed_array_element_holey_smi_elements(this, elements, i, array, bailout_on_hole)
    }
}

impl SerializeFixedArrayElement_3<FixedDoubleArray, { ElementsKind::PACKED_DOUBLE_ELEMENTS as u8 }>
    for JsonStringifier
{
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedDoubleArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        JsonStringifier::serialize_fixed_array_element_packed_double_elements(this, elements, i, array, bailout_on_hole)
    }
}

impl SerializeFixedArrayElement_3<FixedArray, { ElementsKind::PACKED_SMI_ELEMENTS as u8 }> for JsonStringifier {
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        JsonStringifier::serialize_fixed_array_element_packed_smi_elements(this, elements, i, array, bailout_on_hole)
    }
}

impl JsonStringifier {
    pub unsafe fn serialize_array_like_slow(
        this: *mut Self,
        object: DirectHandle<JSReceiver>,
        start: u32,
        length: u32,
    ) -> JsonStringifierResult {
        if !(*this).need_stack {
            (*this).need_stack = true;
            return JsonStringifierResult::NEED_STACK;
        }
        // We need to write out at least two characters per array element.
        if length > MAX_SERIALIZABLE_ARRAY_LENGTH {
            Isolate::throw(
                (*this).isolate,
                Factory::new_invalid_string_length_error(Isolate::factory((*this).isolate)).deref_object(),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return JsonStringifierResult::EXCEPTION;
        }
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        for i in start..length {
            Self::separator(this, i == 0);
            let mut element = Handle::<Object>::new();
            if !JSReceiver::get_element((*this).isolate, object, i).to(&raw mut element) {
                return JsonStringifierResult::EXCEPTION;
            }
            let result = Self::serialize_element(
                this,
                (*this).isolate,
                cast::<Handle<Object>, Handle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(element),
                i as i32,
            );
            if matches!(result, JsonStringifierResult::SUCCESS) {
                continue;
            }
            if matches!(result, JsonStringifierResult::UNCHANGED) {
                // Detect overflow sooner for large sparse arrays.
                if (*this).overflowed {
                    Isolate::throw(
                        (*this).isolate,
                        Factory::new_invalid_string_length_error(Isolate::factory((*this).isolate)).deref_object(),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return JsonStringifierResult::EXCEPTION;
                }
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
            } else {
                return result;
            }
        }
        JsonStringifierResult::SUCCESS
    }
}

/// We need to write out at least two characters per array element.
pub const MAX_SERIALIZABLE_ARRAY_LENGTH: u32 = String::MAX_LENGTH / 2;

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn serialize_js_object(
        this: *mut Self,
        object: Handle<JSObject>,
        key: Handle<Object>,
    ) -> JsonStringifierResult {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        if !(*this).property_list.base.is_null() || !can_fast_serialize_js_object(object.deref(), (*this).isolate) {
            if !(*this).need_stack {
                (*this).need_stack = true;
                return JsonStringifierResult::NEED_STACK;
            }
            let stack_push = Self::stack_push(this, Handle::<Object>::from_handle::<JSObject>(object), key);
            if !matches!(stack_push, JsonStringifierResult::SUCCESS) {
                return stack_push;
            }
            let result =
                Self::serialize_js_receiver_slow(this, DirectHandle::<JSReceiver>::from_handle_js_object(object));
            if !matches!(result, JsonStringifierResult::SUCCESS) {
                return result;
            }
            Self::stack_pop(this);
            return JsonStringifierResult::SUCCESS;
        }
        let map = DirectHandle::<Map>::with_object(
            HeapObject::map(object.arrow().arrow() as *const HeapObject),
            (*this).isolate,
        );
        if Map::number_of_own_descriptors(map.arrow().arrow().arrow()) == 0 {
            Self::append_c_string_literal::<3>(this, rt::literal(b"{}\0"));
            return JsonStringifierResult::SUCCESS;
        }
        let stack_push = Self::stack_push(this, Handle::<Object>::from_handle::<JSObject>(object), key);
        if !matches!(stack_push, JsonStringifierResult::SUCCESS) {
            return stack_push;
        }
        Self::append_character(this, b'{');
        Self::indent(this);
        let mut comma = false;
        let mut range = Map::iterate_own_descriptors(map.arrow().arrow().arrow());
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let mut details = PropertyDetails::empty(PropertyCellType::NoCell);
                let descriptors = Map::instance_descriptors(map.arrow().arrow().arrow());
                let name = DescriptorArray::get_key(descriptors.arrow(), i);
                // TODO(rossberg): Should this throw?
                if !is_string_heap_object(name.base) {
                    break 'next;
                }
                let key_name = handle::<Tagged<String>, String>(
                    cast::<Tagged<Name>, Tagged<String>, String, Name>(name),
                    (*this).isolate,
                );
                details = DescriptorArray::get_details(descriptors.arrow(), i);
                if details.is_dont_enum() {
                    break 'next;
                }
                let mut property = Handle::<UnionHeapNumberBigInt>::new();
                if matches!(details.location(), PropertyLocation::Field)
                    && map.deref().base.base.eq(HeapObject::map(object.arrow().arrow() as *const HeapObject).base.base)
                {
                    let field_index = FieldIndex::for_details(map.deref(), details);
                    if (*this).replacer_function.base.is_null() {
                        // If there's no replacer function, read the raw property to avoid
                        // reboxing doubles in mutable boxes.
                        property = handle::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt>(
                            JSObject::raw_fast_property_at(object.arrow().arrow(), field_index),
                            (*this).isolate,
                        );
                    } else {
                        // Rebox the value if there is a replacer function since it could change
                        // the value in the box.
                        property = JSObject::fast_property_at(
                            (*this).isolate,
                            DirectHandle::<JSObject>::from_handle(object),
                            details.representation(),
                            field_index,
                        );
                    }
                } else {
                    if !(*this).need_stack {
                        (*this).need_stack = true;
                        return JsonStringifierResult::NEED_STACK;
                    }
                    if !cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
                        Object::get_property_or_element(
                            (*this).isolate,
                            DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_object(object),
                            DirectHandle::<Name>::from_handle_string(key_name),
                        ),
                    )
                    .to(&raw mut property)
                    {
                        return JsonStringifierResult::EXCEPTION;
                    }
                }
                // Handle Lazy Closures
                let mut shared = Handle::<SharedFunctionInfo>::new();
                if try_cast_js_any_handle::<SharedFunctionInfo, CastTraitsSharedFunctionInfo>(property, &raw mut shared)
                {
                    let mut closure_infos = <Tagged<PrototypeSharedClosureInfo>>::new();
                    if Map::try_get_prototype_shared_closure_info(map.arrow().arrow().arrow(), &raw mut closure_infos) {
                        let feedback_cell = DirectHandle::<FeedbackCell>::with_object(
                            <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::get_u32(
                                PrototypeSharedClosureInfo::closure_feedback_cell_array(closure_infos.arrow()).arrow()
                                    as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
                                SharedFunctionInfo::feedback_slot(shared.arrow().arrow()) as u32,
                            ),
                            (*this).isolate,
                        );
                        {
                            rt::local!(
                                t = JSFunctionBuilder::construct(
                                    (*this).isolate,
                                    DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                                    DirectHandle::<Context>::from_handle(handle::<Tagged<Context>, Context>(
                                        PrototypeSharedClosureInfo::context(closure_infos.arrow()),
                                        (*this).isolate
                                    ))
                                )
                            );
                            property = Handle::<UnionHeapNumberBigInt>::from_handle::<JSFunction>(
                                JSFunctionBuilder::build(JSFunctionBuilder::set_allocation_type(
                                    JSFunctionBuilder::set_feedback_cell(t, feedback_cell),
                                    AllocationType::Young,
                                )),
                            );
                        }
                    } else {
                        unreachable!();
                    }
                }
                let result = Self::serialize_property(this, property, comma, key_name);
                if !comma && matches!(result, JsonStringifierResult::SUCCESS) {
                    comma = true;
                }
                if matches!(result, JsonStringifierResult::EXCEPTION | JsonStringifierResult::NEED_STACK) {
                    return result;
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        Self::unindent(this);
        if comma {
            Self::new_line(this);
        }
        Self::append_character(this, b'}');
        Self::stack_pop(this);
        JsonStringifierResult::SUCCESS
    }

    pub unsafe fn serialize_js_receiver_slow(
        this: *mut Self,
        object: DirectHandle<JSReceiver>,
    ) -> JsonStringifierResult {
        let mut contents = DirectHandle::<FixedArray>::from_handle((*this).property_list);
        if contents.is_null() {
            if !KeyAccumulator::get_keys_isolate(
                (*this).isolate,
                object,
                KeyCollectionMode::OwnOnly,
                ENUMERABLE_STRINGS,
                GetKeysConversion::ConvertToString,
                false,
                false,
            )
            .to_direct_handle(&raw mut contents)
            {
                return JsonStringifierResult::EXCEPTION;
            }
        }
        Self::append_character(this, b'{');
        Self::indent(this);
        let mut comma = false;
        let contents_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
            contents.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..contents_len {
            let key = Handle::<String>::with_object(
                cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    contents.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                (*this).isolate,
            );
            let mut property = Handle::<Object>::new();
            if !Object::get_property_or_element(
                (*this).isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(object),
                DirectHandle::<Name>::from_handle_string(key),
            )
            .to(&raw mut property)
            {
                return JsonStringifierResult::EXCEPTION;
            }
            let result = Self::serialize_property(
                this,
                cast::<Handle<Object>, Handle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(property),
                comma,
                key,
            );
            if !comma && matches!(result, JsonStringifierResult::SUCCESS) {
                comma = true;
            }
            if matches!(result, JsonStringifierResult::EXCEPTION | JsonStringifierResult::NEED_STACK) {
                return result;
            }
        }
        Self::unindent(this);
        if comma {
            Self::new_line(this);
        }
        Self::append_character(this, b'}');
        JsonStringifierResult::SUCCESS
    }

    pub unsafe fn serialize_js_proxy(
        this: *mut Self,
        object: Handle<JSProxy>,
        key: Handle<Object>,
    ) -> JsonStringifierResult {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let stack_push = Self::stack_push(this, Handle::<Object>::from_handle::<JSProxy>(object), key);
        if !matches!(stack_push, JsonStringifierResult::SUCCESS) {
            return stack_push;
        }
        let is_array = Object::is_array(DirectHandle::<Object>::from_handle_js_proxy(object));
        if is_array.is_nothing() {
            return JsonStringifierResult::EXCEPTION;
        }
        if Maybe::<bool>::from_just(&raw const is_array) {
            let mut length_object = DirectHandle::<Object>::new();
            if !Object::get_length_from_array_like(
                (*this).isolate,
                DirectHandle::<JSReceiver>::from_handle(
                    cast::<Handle<JSProxy>, Handle<JSReceiver>, JSReceiver, JSProxy>(object),
                ),
            )
            .to(&raw mut length_object)
            {
                return JsonStringifierResult::EXCEPTION;
            }
            let mut length: u32 = 0;
            if !Object::to_uint32(length_object.deref_object(), &raw mut length) {
                // Technically, we need to be able to handle lengths outside the
                // uint32_t range. However, we would run into string size overflow
                // if we tried to stringify such an array.
                Isolate::throw(
                    (*this).isolate,
                    Factory::new_invalid_string_length_error(Isolate::factory((*this).isolate)).deref_object(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return JsonStringifierResult::EXCEPTION;
            }
            Self::append_character(this, b'[');
            Self::indent(this);
            let result = Self::serialize_array_like_slow(
                this,
                DirectHandle::<JSReceiver>::from_handle_js_proxy(object),
                0,
                length,
            );
            if !matches!(result, JsonStringifierResult::SUCCESS) {
                return result;
            }
            Self::unindent(this);
            if length > 0 {
                Self::new_line(this);
            }
            Self::append_character(this, b']');
        } else {
            let result =
                Self::serialize_js_receiver_slow(this, DirectHandle::<JSReceiver>::from_handle_js_proxy(object));
            if !matches!(result, JsonStringifierResult::SUCCESS) {
                return result;
            }
        }
        Self::stack_pop(this);
        JsonStringifierResult::SUCCESS
    }
}

pub trait SerializeStringUnchecked<DestChar>: Sized {
    unsafe fn serialize_string_unchecked_(src: ConstVector<u8>, dest: *mut NoExtendBuilder<DestChar>) -> bool;
}

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn serialize_string_unchecked__u8_u8(src: ConstVector<u8>, dest: *mut NoExtendBuilder<u8>) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        let mut required_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            let c = *src.index(i);
            if !do_not_escape(c) {
                if size_of::<u8>() != 1 && is_in_range_u8_u8(c, 0, 255) {
                    // The current character is a surrogate.
                    required_escaping = true;
                    NoExtendBuilder::<u8>::append_substring::<u8>(dest, src.data(), uncopied_src_index, i);
                    rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
                    let double_to_radix_buffer = array_vector::<i8, 2200>(double_to_radix_chars);
                    if c as i32 <= 0xDBFF {
                        // The current character is a leading surrogate.
                        if i.wrapping_add(1) < src.size() {
                            // There is a next character.
                            let next = *src.index(i.wrapping_add(1));
                            if is_in_range_u8_u8(next, 0, 255) {
                                // The next character is a trailing surrogate, meaning this is a
                                // surrogate pair.
                                NoExtendBuilder::<u8>::append(dest, c);
                                NoExtendBuilder::<u8>::append(dest, next);
                                i += 1;
                            } else {
                                // The next character is not a trailing surrogate. Thus, the
                                // current character is a lone leading surrogate.
                                NoExtendBuilder::<u8>::append_c_string(dest, c"\\u".as_ptr());
                                let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                NoExtendBuilder::<u8>::append_string(dest, hex);
                            }
                        } else {
                            // There is no next character. Thus, the current character is a lone
                            // leading surrogate.
                            NoExtendBuilder::<u8>::append_c_string(dest, c"\\u".as_ptr());
                            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                            NoExtendBuilder::<u8>::append_string(dest, hex);
                        }
                    } else {
                        // The current character is a lone trailing surrogate. (If it had been
                        // preceded by a leading surrogate, we would've ended up in the other
                        // branch earlier on, and the current character would've been handled
                        // as part of the surrogate pair already.)
                        NoExtendBuilder::<u8>::append_c_string(dest, c"\\u".as_ptr());
                        let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                        NoExtendBuilder::<u8>::append_string(dest, hex);
                    }
                    uncopied_src_index = i.wrapping_add(1);
                } else {
                    required_escaping = true;
                    NoExtendBuilder::<u8>::append_substring::<u8>(dest, src.data(), uncopied_src_index, i);
                    NoExtendBuilder::<u8>::append_c_string(
                        dest,
                        (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
                    );
                    uncopied_src_index = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        NoExtendBuilder::<u8>::append_substring::<u8>(dest, src.data(), uncopied_src_index, src.size());
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn serialize_string_unchecked__u8_u16(src: ConstVector<u8>, dest: *mut NoExtendBuilder<u16>) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        let mut required_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            let c = *src.index(i);
            if !do_not_escape(c) {
                if size_of::<u8>() != 1 && is_in_range_u8_u8(c, 0, 255) {
                    // The current character is a surrogate.
                    required_escaping = true;
                    NoExtendBuilder::<u16>::append_substring::<u8>(dest, src.data(), uncopied_src_index, i);
                    rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
                    let double_to_radix_buffer = array_vector::<i8, 2200>(double_to_radix_chars);
                    if c as i32 <= 0xDBFF {
                        // The current character is a leading surrogate.
                        if i.wrapping_add(1) < src.size() {
                            // There is a next character.
                            let next = *src.index(i.wrapping_add(1));
                            if is_in_range_u8_u8(next, 0, 255) {
                                // The next character is a trailing surrogate, meaning this is a
                                // surrogate pair.
                                NoExtendBuilder::<u16>::append(dest, c as u16);
                                NoExtendBuilder::<u16>::append(dest, next as u16);
                                i += 1;
                            } else {
                                // The next character is not a trailing surrogate. Thus, the
                                // current character is a lone leading surrogate.
                                NoExtendBuilder::<u16>::append_c_string(dest, c"\\u".as_ptr());
                                let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                NoExtendBuilder::<u16>::append_string(dest, hex);
                            }
                        } else {
                            // There is no next character. Thus, the current character is a lone
                            // leading surrogate.
                            NoExtendBuilder::<u16>::append_c_string(dest, c"\\u".as_ptr());
                            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                            NoExtendBuilder::<u16>::append_string(dest, hex);
                        }
                    } else {
                        // The current character is a lone trailing surrogate. (If it had been
                        // preceded by a leading surrogate, we would've ended up in the other
                        // branch earlier on, and the current character would've been handled
                        // as part of the surrogate pair already.)
                        NoExtendBuilder::<u16>::append_c_string(dest, c"\\u".as_ptr());
                        let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                        NoExtendBuilder::<u16>::append_string(dest, hex);
                    }
                    uncopied_src_index = i.wrapping_add(1);
                } else {
                    required_escaping = true;
                    NoExtendBuilder::<u16>::append_substring::<u8>(dest, src.data(), uncopied_src_index, i);
                    NoExtendBuilder::<u16>::append_c_string(
                        dest,
                        (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
                    );
                    uncopied_src_index = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        NoExtendBuilder::<u16>::append_substring::<u8>(dest, src.data(), uncopied_src_index, src.size());
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn serialize_string_unchecked__u16(src: ConstVector<u16>, dest: *mut NoExtendBuilder<u16>) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        let mut required_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            let c = *src.index(i);
            if !do_not_escape_u16(c) {
                if size_of::<u16>() != 1 && is_in_range_3(c, 0xD800, 0xDFFF) {
                    // The current character is a surrogate.
                    required_escaping = true;
                    NoExtendBuilder::<u16>::append_substring::<u16>(dest, src.data(), uncopied_src_index, i);
                    rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
                    let double_to_radix_buffer = array_vector::<i8, 2200>(double_to_radix_chars);
                    if c <= 0xDBFF {
                        // The current character is a leading surrogate.
                        if i.wrapping_add(1) < src.size() {
                            // There is a next character.
                            let next = *src.index(i.wrapping_add(1));
                            if is_in_range_3(next, 0xDC00, 0xDFFF) {
                                // The next character is a trailing surrogate, meaning this is a
                                // surrogate pair.
                                NoExtendBuilder::<u16>::append(dest, c);
                                NoExtendBuilder::<u16>::append(dest, next);
                                i += 1;
                            } else {
                                // The next character is not a trailing surrogate. Thus, the
                                // current character is a lone leading surrogate.
                                NoExtendBuilder::<u16>::append_c_string(dest, c"\\u".as_ptr());
                                let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                NoExtendBuilder::<u16>::append_string(dest, hex);
                            }
                        } else {
                            // There is no next character. Thus, the current character is a lone
                            // leading surrogate.
                            NoExtendBuilder::<u16>::append_c_string(dest, c"\\u".as_ptr());
                            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                            NoExtendBuilder::<u16>::append_string(dest, hex);
                        }
                    } else {
                        // The current character is a lone trailing surrogate. (If it had been
                        // preceded by a leading surrogate, we would've ended up in the other
                        // branch earlier on, and the current character would've been handled
                        // as part of the surrogate pair already.)
                        NoExtendBuilder::<u16>::append_c_string(dest, c"\\u".as_ptr());
                        let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                        NoExtendBuilder::<u16>::append_string(dest, hex);
                    }
                    uncopied_src_index = i.wrapping_add(1);
                } else {
                    required_escaping = true;
                    NoExtendBuilder::<u16>::append_substring::<u16>(dest, src.data(), uncopied_src_index, i);
                    NoExtendBuilder::<u16>::append_c_string(
                        dest,
                        (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
                    );
                    uncopied_src_index = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        NoExtendBuilder::<u16>::append_substring::<u16>(dest, src.data(), uncopied_src_index, src.size());
        required_escaping
    }
}

impl SerializeStringUnchecked<u8> for JsonStringifier {
    #[inline(always)]
    unsafe fn serialize_string_unchecked_(src: ConstVector<u8>, dest: *mut NoExtendBuilder<u8>) -> bool {
        JsonStringifier::serialize_string_unchecked__u8_u8(src, dest)
    }
}

impl SerializeStringUnchecked<u16> for JsonStringifier {
    #[inline(always)]
    unsafe fn serialize_string_unchecked_(src: ConstVector<u8>, dest: *mut NoExtendBuilder<u16>) -> bool {
        JsonStringifier::serialize_string_unchecked__u8_u16(src, dest)
    }
}

pub trait SerializeString<SrcChar, DestChar, const RAW_JSON: bool>: Sized {
    unsafe fn serialize_string_(
        this: *mut JsonStringifier,
        string: Tagged<String>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool;
}

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn serialize_string__u16(
        this: *mut Self,
        string: Tagged<String>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool {
        let mut required_escaping = false;
        Self::append::<u16>(this, b'"');
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = String::get_char_vector_u16(string.arrow(), no_gc);
        if Self::escaped_length_if_current_part_fits(this, vector.size()) {
            rt::scoped!(
                NoExtendBuilder<u16>,
                no_extend = NoExtendBuilder::<u16>::new(
                    ((*this).part_ptr as *mut u16).add((*this).current_index),
                    &raw mut (*this).current_index
                )
            );
            required_escaping = Self::serialize_string_unchecked__u16(vector, &raw mut no_extend);
        } else {
            let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                let c = *vector.at(i);
                if !do_not_escape_u16(c) {
                    if size_of::<u16>() != 1 && is_in_range_3(c, 0xD800, 0xDFFF) {
                        // The current character is a surrogate.
                        required_escaping = true;
                        Self::append_substring::<u16>(this, vector.data(), uncopied_src_index, i);
                        rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
                        let double_to_radix_buffer = array_vector::<i8, 2200>(double_to_radix_chars);
                        if c <= 0xDBFF {
                            // The current character is a leading surrogate.
                            if i.wrapping_add(1) < vector.size() {
                                // There is a next character.
                                let next = *vector.at(i.wrapping_add(1));
                                if is_in_range_3(next, 0xDC00, 0xDFFF) {
                                    // The next character is a trailing surrogate, meaning this is a
                                    // surrogate pair.
                                    Self::append_u16::<u16>(this, c);
                                    Self::append_u16::<u16>(this, next);
                                    i += 1;
                                } else {
                                    // The next character is not a trailing surrogate. Thus, the
                                    // current character is a lone leading surrogate.
                                    Self::append_c_string_literal::<3>(this, rt::literal(b"\\u\0"));
                                    let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                    Self::append_string(this, hex);
                                }
                            } else {
                                // There is no next character. Thus, the current character is a
                                // lone leading surrogate.
                                Self::append_c_string_literal::<3>(this, rt::literal(b"\\u\0"));
                                let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                Self::append_string(this, hex);
                            }
                        } else {
                            // The current character is a lone trailing surrogate. (If it had
                            // been preceded by a leading surrogate, we would've ended up in the
                            // other branch earlier on, and the current character would've been
                            // handled as part of the surrogate pair already.)
                            Self::append_c_string_literal::<3>(this, rt::literal(b"\\u\0"));
                            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                            Self::append_string(this, hex);
                        }
                        uncopied_src_index = i.wrapping_add(1);
                    } else {
                        required_escaping = true;
                        Self::append_substring::<u16>(this, vector.data(), uncopied_src_index, i);
                        Self::append_c_string_i8(
                            this,
                            (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
                        );
                        uncopied_src_index = i.wrapping_add(1);
                    }
                }
                i = i.wrapping_add(1);
            }
            Self::append_substring::<u16>(this, vector.data(), uncopied_src_index, vector.size());
        }
        Self::append::<u16>(this, b'"');
        required_escaping
    }
}

impl<DestChar: Copy> SerializeString<u8, DestChar, false> for JsonStringifier
where
    Self: SerializeStringUnchecked<DestChar>,
{
    #[inline(always)]
    unsafe fn serialize_string_(
        this: *mut Self,
        string: Tagged<String>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool {
        JsonStringifier::serialize_string__u8::<DestChar>(this, string, no_gc)
    }
}

impl<SrcChar: Copy, DestChar: Copy> SerializeString<SrcChar, DestChar, true> for JsonStringifier
where
    String: GetCharVector<SrcChar>,
    *mut DestChar: CopyChars<SrcChar>,
    *mut u8: CopyChars<SrcChar>,
    *mut u16: CopyChars<SrcChar>,
{
    #[inline(always)]
    unsafe fn serialize_string_(
        this: *mut Self,
        string: Tagged<String>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool {
        JsonStringifier::serialize_string_::<SrcChar, DestChar>(this, string, no_gc)
    }
}

impl SerializeString<u16, u16, false> for JsonStringifier {
    #[inline(always)]
    unsafe fn serialize_string_(
        this: *mut Self,
        string: Tagged<String>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool {
        JsonStringifier::serialize_string__u16(this, string, no_gc)
    }
}

impl JsonStringifier {
    /// Tries to do fast-path serialization for a property key, and returns whether
    /// it was successful.
    pub unsafe fn try_serialize_simple_property_key_u8(
        this: *mut Self,
        key: Tagged<String>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool {
        let roots = ReadOnlyRoots::from_isolate((*this).isolate);
        if HeapObject::map(key.arrow() as *const HeapObject).base.base.ne(roots
            .internalized_one_byte_string_map()
            .base
            .base
            .base)
        {
            return false;
        }
        if !SimplePropertyKeyCache::contains(&raw mut (*this).key_cache, key) {
            return false;
        }
        let length = String::length(key.arrow()) as usize;
        // CopyChars has fast paths for small integer lengths, and is generally a
        // little faster if we round the length up to the nearest 4. This is still
        // within the bounds of the object on the heap, because object alignment is
        // never less than 4 for any build configuration.
        let rounding: i32 = 4;
        let copy_length = round_up_usize(length, rounding as isize);
        // Add three for the quote marks and colon, to determine how much output space
        // is needed. We might actually require a little less output space than this,
        // depending on how much rounding happened above, but it's more important to
        // compute the requirement quickly than to be precise.
        let required_length = copy_length.wrapping_add(3);
        if !Self::current_part_can_fit(this, required_length) {
            return false;
        }
        rt::scoped!(
            NoExtendBuilder<u8>,
            no_extend = NoExtendBuilder::<u8>::new(
                ((*this).part_ptr as *mut u8).add((*this).current_index),
                &raw mut (*this).current_index
            )
        );
        NoExtendBuilder::<u8>::append(&raw mut no_extend, b'"');
        let chars = ConstVector::<u8>::with_data(
            SeqOneByteString::get_chars(
                cast::<Tagged<String>, Tagged<SeqOneByteString>, SeqOneByteString, String>(key).arrow(),
                *no_gc,
            ),
            copy_length,
        );
        NoExtendBuilder::<u8>::append_chars(&raw mut no_extend, chars, length);
        NoExtendBuilder::<u8>::append(&raw mut no_extend, b'"');
        NoExtendBuilder::<u8>::append(&raw mut no_extend, b':');
        true
    }

    pub unsafe fn try_serialize_simple_property_key_u16(
        this: *mut Self,
        key: Tagged<String>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool {
        let roots = ReadOnlyRoots::from_isolate((*this).isolate);
        if HeapObject::map(key.arrow() as *const HeapObject).base.base.ne(roots
            .internalized_one_byte_string_map()
            .base
            .base
            .base)
        {
            return false;
        }
        if !SimplePropertyKeyCache::contains(&raw mut (*this).key_cache, key) {
            return false;
        }
        let length = String::length(key.arrow()) as usize;
        let copy_length = length;
        // Add three for the quote marks and colon, to determine how much output space
        // is needed. We might actually require a little less output space than this,
        // depending on how much rounding happened above, but it's more important to
        // compute the requirement quickly than to be precise.
        let required_length = copy_length + 3;
        if !Self::current_part_can_fit(this, required_length) {
            return false;
        }
        rt::scoped!(
            NoExtendBuilder<u16>,
            no_extend = NoExtendBuilder::<u16>::new(
                ((*this).part_ptr as *mut u16).add((*this).current_index),
                &raw mut (*this).current_index
            )
        );
        NoExtendBuilder::<u16>::append(&raw mut no_extend, b'"' as u16);
        let chars = ConstVector::<u8>::with_data(
            SeqOneByteString::get_chars(
                cast::<Tagged<String>, Tagged<SeqOneByteString>, SeqOneByteString, String>(key).arrow(),
                *no_gc,
            ),
            copy_length,
        );
        NoExtendBuilder::<u16>::append_chars(&raw mut no_extend, chars, length);
        NoExtendBuilder::<u16>::append(&raw mut no_extend, b'"' as u16);
        NoExtendBuilder::<u16>::append(&raw mut no_extend, b':' as u16);
        true
    }

    #[inline(always)]
    pub unsafe fn new_line(this: *mut Self) {
        if (*this).gap.is_null() {
            return;
        }
        Self::new_line_outline(this);
    }

    #[inline(never)]
    pub unsafe fn new_line_outline(this: *mut Self) {
        Self::append_character(this, b'\n');
        let mut i: i32 = 0;
        while i < (*this).indent {
            Self::append_c_string_u16(this, (*this).gap);
            i += 1;
        }
    }

    #[inline(always)]
    pub unsafe fn separator(this: *mut Self, first: bool) {
        if !first {
            Self::append_character(this, b',');
        }
        Self::new_line(this);
    }

    #[inline(always)]
    pub unsafe fn serialize_deferred_key(this: *mut Self, deferred_comma: bool, deferred_key: Handle<Object>) {
        Self::separator(this, !deferred_comma);
        let string_key = cast::<Handle<Object>, Handle<String>, String, Object>(deferred_key);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let wrote_simple: bool = if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            Self::try_serialize_simple_property_key_u8(this, string_key.deref(), &raw const no_gc)
        } else {
            Self::try_serialize_simple_property_key_u16(this, string_key.deref(), &raw const no_gc)
        };
        if !wrote_simple {
            let required_escaping = Self::serialize_string::<false>(this, string_key);
            if !required_escaping {
                SimplePropertyKeyCache::try_insert(&raw mut (*this).key_cache, string_key.deref());
            }
            Self::append_character(this, b':');
        }
        if !(*this).gap.is_null() {
            Self::append_character(this, b' ');
        }
    }

    #[inline(never)]
    pub unsafe fn extend(this: *mut Self) {
        if (*this).part_length >= String::MAX_LENGTH as usize {
            // Set the flag and carry on. Delay throwing the exception till the end.
            (*this).current_index = 0;
            (*this).overflowed = true;
            return;
        }
        (*this).part_length = (*this).part_length.wrapping_mul(Self::PART_LENGTH_GROWTH_FACTOR);
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            let tmp_ptr = rt::operator_new(rt::array_size::<u8>((*this).part_length, 0)) as *mut u8;
            rt::memcpy(tmp_ptr as *mut rt::c_void, (*this).one_byte_ptr as *const rt::c_void, (*this).current_index);
            if (*this).one_byte_ptr != &raw mut (*this).one_byte_array as *mut u8 {
                if !(*this).one_byte_ptr.is_null() {
                    rt::operator_delete((*this).one_byte_ptr as *mut rt::c_void);
                }
            }
            (*this).one_byte_ptr = tmp_ptr;
            (*this).part_ptr = (*this).one_byte_ptr as *mut rt::c_void;
        } else {
            let tmp_ptr = rt::operator_new(rt::array_size::<u16>((*this).part_length, 0)) as *mut u16;
            let mut i: u32 = 0;
            while (i as usize) < (*this).current_index {
                *tmp_ptr.offset(i as isize) = *(*this).two_byte_ptr.offset(i as isize);
                i = i.wrapping_add(1);
            }
            if !(*this).two_byte_ptr.is_null() {
                rt::operator_delete((*this).two_byte_ptr as *mut rt::c_void);
            }
            (*this).two_byte_ptr = tmp_ptr;
            (*this).part_ptr = (*this).two_byte_ptr as *mut rt::c_void;
        }
    }

    #[inline(never)]
    pub unsafe fn change_encoding(this: *mut Self) {
        (*this).encoding = StringEncoding::TWO_BYTE_ENCODING;
        (*this).two_byte_ptr = rt::operator_new(rt::array_size::<u16>((*this).part_length, 0)) as *mut u16;
        let mut i: u32 = 0;
        while (i as usize) < (*this).current_index {
            *(*this).two_byte_ptr.offset(i as isize) = *(*this).one_byte_ptr.offset(i as isize) as u16;
            i = i.wrapping_add(1);
        }
        (*this).part_ptr = (*this).two_byte_ptr as *mut rt::c_void;
        if (*this).one_byte_ptr != &raw mut (*this).one_byte_array as *mut u8 {
            if !(*this).one_byte_ptr.is_null() {
                rt::operator_delete((*this).one_byte_ptr as *mut rt::c_void);
            }
        }
        (*this).one_byte_ptr = std::ptr::null_mut::<u8>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutBuffer<Char> {
    pub allocator: *mut AccountingAllocator,
    pub stack_buffer: [Char; STACK_BUFFER_SIZE],
    pub stack_buffer_size: usize,
    pub cur: *mut Char,
    pub segment_end: *mut Char,
    pub zone: optional_2<Zone, OptionalMoveBaseZone>,
    pub segments: optional_2<
        ZoneList<Vector<Char>>,
        __optional_move_base<ZoneList<Vector<Char>>, OptionalDestructBaseTrue<ZoneList<Vector<Char>>>>,
    >,
}

impl<Char: Copy> OutBuffer<Char> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { optional_2::<Zone, OptionalMoveBaseZone>::destroy(&raw mut (*this).zone); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, allocator: *mut AccountingAllocator) {
        (*this).allocator = allocator;
        (*this).zone = optional_2::<Zone, OptionalMoveBaseZone>::new();
        (*this).segments = optional_2::<
            ZoneList<Vector<Char>>,
            __optional_move_base<ZoneList<Vector<Char>>, OptionalDestructBaseTrue<ZoneList<Vector<Char>>>>,
        >::new();
        (*this).cur = &raw mut (*this).stack_buffer as *mut Char;
        (*this).segment_end = (*this).cur.add(STACK_BUFFER_SIZE);
    }

    #[inline]
    pub unsafe fn append<SrcChar: Copy>(this: *mut Self, chars: *const SrcChar, length: usize)
    where
        *mut Char: CopyChars<SrcChar>,
    {
        <*mut Char as CopyChars<SrcChar>>::copy_chars((*this).cur, chars, length);
        (*this).cur = (*this).cur.add(length);
    }

    #[inline]
    pub unsafe fn ensure_capacity(this: *mut Self, size: usize) -> bool
    where
        Self: Extend,
    {
        if size <= Self::segment_free_chars(this) {
            return true;
        }
        if size > String::MAX_LENGTH as usize {
            return false;
        }
        <Self as Extend>::extend(this, size);
        true
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize {
        if Self::zone_used(this) {
            let mut length = (*this).stack_buffer_size;
            for i in 0..ZoneList::<Vector<Char>>::length(optional_2::<
                ZoneList<Vector<Char>>,
                __optional_move_base<ZoneList<Vector<Char>>, OptionalDestructBaseTrue<ZoneList<Vector<Char>>>>,
            >::arrow(&raw const (*this).segments))
            .wrapping_sub(1)
            {
                length = length.wrapping_add(
                    (*ZoneList::<Vector<Char>>::at(
                        optional_2::<
                            ZoneList<Vector<Char>>,
                            __optional_move_base<
                                ZoneList<Vector<Char>>,
                                OptionalDestructBaseTrue<ZoneList<Vector<Char>>>,
                            >,
                        >::arrow(&raw const (*this).segments),
                        i,
                    ))
                    .size(),
                );
            }
            length = length.wrapping_add(Self::cur_segment_length(this));
            length
        } else {
            Self::stack_buffer_length(this)
        }
    }

    #[inline]
    pub unsafe fn copy_to<Dst: Copy>(this: *mut Self, mut dst: *mut Dst)
    where
        *mut Dst: CopyChars<Char>,
    {
        if Self::zone_used(this) {
            // Copy stack segment.
            <*mut Dst as CopyChars<Char>>::copy_chars(
                dst,
                &raw mut (*this).stack_buffer as *const Char,
                (*this).stack_buffer_size,
            );
            dst = dst.add((*this).stack_buffer_size);
            // Copy full segments.
            let mut i: i32 = 0;
            while i < ZoneList::<Vector<Char>>::length(optional_2::<
                ZoneList<Vector<Char>>,
                __optional_move_base<ZoneList<Vector<Char>>, OptionalDestructBaseTrue<ZoneList<Vector<Char>>>>,
            >::arrow_mut_2(&raw mut (*this).segments))
            .wrapping_sub(1)
            {
                let segment = *ZoneList::<Vector<Char>>::index(
                    optional_2::<
                        ZoneList<Vector<Char>>,
                        __optional_move_base<ZoneList<Vector<Char>>, OptionalDestructBaseTrue<ZoneList<Vector<Char>>>>,
                    >::value_mut(&raw mut (*this).segments),
                    i,
                );
                let segment_length = segment.size();
                <*mut Dst as CopyChars<Char>>::copy_chars(dst, segment.begin(), segment_length);
                dst = dst.add(segment_length);
                i += 1;
            }
            // Copy last (partially filled) segment.
            let segment = *ZoneList::<Vector<Char>>::last(optional_2::<
                ZoneList<Vector<Char>>,
                __optional_move_base<ZoneList<Vector<Char>>, OptionalDestructBaseTrue<ZoneList<Vector<Char>>>>,
            >::arrow_mut_2(&raw mut (*this).segments));
            <*mut Dst as CopyChars<Char>>::copy_chars(dst, segment.begin(), Self::cur_segment_length(this));
        } else {
            // Copy (partially filled) stack segment.
            <*mut Dst as CopyChars<Char>>::copy_chars(
                dst,
                &raw mut (*this).stack_buffer as *const Char,
                Self::stack_buffer_length(this),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn segment_free_chars(this: *const Self) -> usize {
        rt::ptr_diff((*this).segment_end, (*this).cur) as usize
    }

    #[inline(always)]
    pub unsafe fn stack_buffer_length(this: *const Self) -> usize {
        rt::ptr_diff((*this).cur, &raw const (*this).stack_buffer as *const Char) as usize
    }

    #[inline(always)]
    pub unsafe fn cur_segment_length(this: *const Self) -> usize {
        rt::ptr_diff(
            (*this).cur,
            (*ZoneList::<Vector<Char>>::last(optional_2::<
                ZoneList<Vector<Char>>,
                __optional_move_base<ZoneList<Vector<Char>>, OptionalDestructBaseTrue<ZoneList<Vector<Char>>>>,
            >::arrow(&raw const (*this).segments)))
            .begin(),
        ) as usize
    }

    #[inline(always)]
    pub unsafe fn segment_capacity(this: *mut Self, segment: usize) -> usize {
        1u32.wrapping_shl(
            segment.wrapping_add(INITIAL_SEGMENT_SIZE_HIGHEST_BIT as usize).min(MAX_SEGMENT_SIZE_HIGHEST_BIT as usize)
                as u32,
        ) as usize
    }

    #[inline(always)]
    pub unsafe fn zone_used(this: *const Self) -> bool {
        OptionalStorageBaseZone::has_value_2(&raw const (*this).zone.base.base.base.base.base)
    }
}

impl OutBuffer<u8> {
    #[inline(always)]
    pub unsafe fn append_character_i8(this: *mut Self, c: i8) {
        let v = (*this).cur;
        (*this).cur = v.add(1);
        *v = c as u8;
    }

    #[inline(never)]
    pub unsafe fn extend(this: *mut Self, min_size: usize) {
        if Self::zone_used(this) {
            Vector::<u8>::truncate(
                ZoneList::<Vector<u8>>::last(OptionalU8VectorZoneList::arrow_mut_2(&raw mut (*this).segments)),
                Self::cur_segment_length(this),
            );
        } else {
            (*this).stack_buffer_size = Self::stack_buffer_length(this);
            optional_2::<Zone, OptionalMoveBaseZone>::emplace_accounting_allocator(
                &raw mut (*this).zone,
                &raw mut (*this).allocator,
                JSON_STRINGIFIER_ZONE_NAME.p(),
            );
            OptionalU8VectorZoneList::emplace_0_2::<i32, *mut Zone, i32, *mut Zone>(
                &raw mut (*this).segments,
                &mut 1,
                &mut optional_2::<Zone, OptionalMoveBaseZone>::value_mut_2(&raw mut (*this).zone),
            );
        }
        let new_segment_size = min_size.max(Self::segment_capacity(
            this,
            ZoneList::<Vector<u8>>::length(OptionalU8VectorZoneList::arrow_mut_2(&raw mut (*this).segments)) as usize,
        ));
        ZoneList::<Vector<u8>>::add(
            OptionalU8VectorZoneList::arrow_mut_2(&raw mut (*this).segments),
            &Zone::allocate_vector_2::<u8>(
                optional_2::<Zone, OptionalMoveBaseZone>::arrow_mut(&raw mut (*this).zone),
                new_segment_size,
            ),
            optional_2::<Zone, OptionalMoveBaseZone>::value_mut_2(&raw mut (*this).zone),
        );
        (*this).cur =
            (*ZoneList::<Vector<u8>>::last(OptionalU8VectorZoneList::arrow_mut_2(&raw mut (*this).segments))).begin();
        (*this).segment_end =
            (*ZoneList::<Vector<u8>>::last(OptionalU8VectorZoneList::arrow_mut_2(&raw mut (*this).segments))).end();
    }
}

impl OutBuffer<u16> {
    #[inline(always)]
    pub unsafe fn append_character_i8(this: *mut Self, c: i8) {
        let v = (*this).cur;
        (*this).cur = v.add(1);
        *v = c as u16;
    }

    #[inline(always)]
    pub unsafe fn append_character_u16(this: *mut Self, c: u16) {
        let v = (*this).cur;
        (*this).cur = v.add(1);
        *v = c;
    }

    #[inline(never)]
    pub unsafe fn extend(this: *mut Self, min_size: usize) {
        if Self::zone_used(this) {
            Vector::<u16>::truncate(
                ZoneList::<Vector<u16>>::last(OptionalU16VectorZoneList::arrow_mut_2(&raw mut (*this).segments)),
                Self::cur_segment_length(this),
            );
        } else {
            (*this).stack_buffer_size = Self::stack_buffer_length(this);
            optional_2::<Zone, OptionalMoveBaseZone>::emplace_accounting_allocator(
                &raw mut (*this).zone,
                &raw mut (*this).allocator,
                JSON_STRINGIFIER_ZONE_NAME.p(),
            );
            OptionalU16VectorZoneList::emplace_0_2::<i32, *mut Zone, i32, *mut Zone>(
                &raw mut (*this).segments,
                &mut 1,
                &mut optional_2::<Zone, OptionalMoveBaseZone>::value_mut_2(&raw mut (*this).zone),
            );
        }
        let new_segment_size = min_size.max(Self::segment_capacity(
            this,
            ZoneList::<Vector<u16>>::length(OptionalU16VectorZoneList::arrow_mut_2(&raw mut (*this).segments)) as usize,
        ));
        ZoneList::<Vector<u16>>::add(
            OptionalU16VectorZoneList::arrow_mut_2(&raw mut (*this).segments),
            &Zone::allocate_vector::<u16>(
                optional_2::<Zone, OptionalMoveBaseZone>::arrow_mut(&raw mut (*this).zone),
                new_segment_size,
            ),
            optional_2::<Zone, OptionalMoveBaseZone>::value_mut_2(&raw mut (*this).zone),
        );
        (*this).cur =
            (*ZoneList::<Vector<u16>>::last(OptionalU16VectorZoneList::arrow_mut_2(&raw mut (*this).segments))).begin();
        (*this).segment_end =
            (*ZoneList::<Vector<u16>>::last(OptionalU16VectorZoneList::arrow_mut_2(&raw mut (*this).segments))).end();
    }
}

pub const INITIAL_SEGMENT_SIZE_HIGHEST_BIT: u8 = 11;

pub const MAX_SEGMENT_SIZE_HIGHEST_BIT: u8 = 15;

pub const STACK_BUFFER_SIZE: usize = 256;

pub trait AppendCharacter<SrcChar>: Sized {
    unsafe fn append_character(this: *mut Self, c: SrcChar);
}

impl AppendCharacter<i8> for OutBuffer<u8> {
    #[inline(always)]
    unsafe fn append_character(this: *mut Self, c: i8) { OutBuffer::<u8>::append_character_i8(this, c) }
}

impl AppendCharacter<i8> for OutBuffer<u16> {
    #[inline(always)]
    unsafe fn append_character(this: *mut Self, c: i8) { OutBuffer::<u16>::append_character_i8(this, c) }
}

impl AppendCharacter<u16> for OutBuffer<u16> {
    #[inline(always)]
    unsafe fn append_character(this: *mut Self, c: u16) { OutBuffer::<u16>::append_character_u16(this, c) }
}

pub trait Extend: Sized {
    unsafe fn extend(this: *mut Self, min_size: usize);
}

impl Extend for OutBuffer<u8> {
    #[inline(always)]
    unsafe fn extend(this: *mut Self, min_size: usize) { OutBuffer::<u8>::extend(this, min_size) }
}

impl Extend for OutBuffer<u16> {
    #[inline(always)]
    unsafe fn extend(this: *mut Self, min_size: usize) { OutBuffer::<u16>::extend(this, min_size) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastJsonStringifierResult {
    SUCCESS,
    JS_OBJECT,
    JS_ARRAY,
    UNDEFINED,
    CHANGE_ENCODING,
    SLOW_PATH,
    EXCEPTION,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastJsonStringifierObjectKeyResult {
    Success,
    /// Two-byte key in one-byte stringifier.
    ChangeEncoding,
    /// Two-byte key (in two-byte stringifier) or requires escaping.
    SlowKey,
    /// Extending the buffer failed.
    SlowPath,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationRecord {
    pub type_: ContinuationRecordType,
    pub object: TaggedUnion<UnionHeapNumberFixedArrayBase, TaggedObject>,
    pub bytes: [u64; 2],
}

impl ContinuationRecord {
    #[inline(always)]
    pub unsafe fn js_array_value(&self) -> *mut ContinuationRecordStruct {
        &raw const self.bytes as *mut ContinuationRecordStruct
    }

    #[inline(always)]
    pub unsafe fn js_object_value(&self) -> *mut ContinuationRecordStruct_2 {
        &raw const self.bytes as *mut ContinuationRecordStruct_2
    }

    #[inline(always)]
    pub unsafe fn object_key_value(&self) -> *mut ContinuationRecordStruct_3 {
        &raw const self.bytes as *mut ContinuationRecordStruct_3
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContinuationRecordType {
    Object,
    Array,
    ObjectResume_FastIterable,
    ObjectResume_SlowIterable,
    ObjectResume_Uninitialized,
    ArrayResume,
    ArrayResume_Holey,
    ArrayResume_WithInterrupts,
    ArrayResume_Holey_WithInterrupts,
    /// Resume after encoding change.
    /// Object is any simple object that can be serialized
    /// successfully with try_serialize_simple_object().
    SimpleObject,
    /// For encoding changes triggered by object keys.
    /// This is required (instead of simply resuming with the
    /// object/index that triggered the change), to avoid
    /// re-serializing '{' if the first property key triggered
    /// the change.
    ObjectKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationRecordStruct {
    pub index: u32,
    pub length: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationRecordStruct_2 {
    pub descriptor_idx: u16,
    pub nof_descriptors: u16,
    pub in_object_properties: u8,
    pub in_object_properties_start: u8,
    pub descriptors: Tagged<DescriptorArray>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationRecordStruct_3 {
    pub comma: bool,
}

impl ContinuationRecordType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn type_(number: u32) -> Self {
        if !matches!(number, 0..=10) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ContinuationRecord {
    #[inline]
    pub unsafe fn for_simple_object(obj: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>) -> Self {
        Self::with_index(
            ContinuationRecordType::SimpleObject,
            TaggedUnion::<UnionHeapNumberFixedArrayBase, TaggedObject>::from_tagged_union_2::<UnionHeapNumberBigInt>(
                obj,
            ),
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn for_js_any(
        obj: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
        result: FastJsonStringifierResult,
    ) -> Self {
        Self::with_index(
            Self::continuation_type_from_result(result),
            TaggedUnion::<UnionHeapNumberFixedArrayBase, TaggedObject>::from_tagged_union_2::<UnionHeapNumberBigInt>(
                obj,
            ),
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn for_js_array(obj: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>) -> Self {
        Self::with_index(
            ContinuationRecordType::Array,
            TaggedUnion::<UnionHeapNumberFixedArrayBase, TaggedObject>::from_tagged_union_2::<UnionHeapNumberBigInt>(
                obj,
            ),
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn for_js_array_resume<const N: u32>(obj: Tagged<FixedArrayBase>, index: u32, length: u32) -> Self {
        Self::with_index(
            ContinuationRecordType::type_(N),
            TaggedUnion::<UnionHeapNumberFixedArrayBase, TaggedObject>::from_tagged::<FixedArrayBase>(obj),
            index,
            length,
        )
    }

    #[inline]
    pub unsafe fn for_js_object_resume<const FAST_ITERABLE_STATE: u8>(
        obj: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
        descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
    ) -> Self {
        let mut type_ = ContinuationRecordType::Object;
        match FastIterableState::fast_iterable_state(FAST_ITERABLE_STATE) {
            FastIterableState::JsonFast => {
                type_ = ContinuationRecordType::ObjectResume_FastIterable;
            }
            FastIterableState::JsonSlow => {
                type_ = ContinuationRecordType::ObjectResume_SlowIterable;
            }
            FastIterableState::Unknown => {
                type_ = ContinuationRecordType::ObjectResume_Uninitialized;
            }
        }
        Self::with_descriptor_idx(
            type_,
            TaggedUnion::<UnionHeapNumberFixedArrayBase, TaggedObject>::from_tagged_union_2::<UnionHeapNumberBigInt>(
                obj,
            ),
            descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
        )
    }

    #[inline]
    pub unsafe fn for_js_object(obj: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>) -> Self {
        Self::with_descriptor_idx(
            ContinuationRecordType::Object,
            TaggedUnion::<UnionHeapNumberFixedArrayBase, TaggedObject>::from_tagged_union_2::<UnionHeapNumberBigInt>(
                obj,
            ),
            0,
            0,
            0,
            0,
            <Tagged<DescriptorArray>>::new(),
        )
    }

    #[inline]
    pub unsafe fn for_object_key(key: Tagged<String>, comma: bool) -> Self {
        Self::new(
            ContinuationRecordType::ObjectKey,
            TaggedUnion::<UnionHeapNumberFixedArrayBase, TaggedObject>::from_tagged::<String>(key),
            comma,
        )
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> ContinuationRecordType { (*this).type_ }

    #[inline]
    pub unsafe fn object(this: *const Self) -> TaggedUnion<UnionHeapNumberFixedArrayBase, TaggedObject> {
        (*this).object
    }

    #[inline]
    pub unsafe fn simple_object(this: *const Self) -> TaggedUnion<UnionHeapNumberBigInt, TaggedObject> {
        cast::<
            TaggedUnion<UnionHeapNumberFixedArrayBase, TaggedObject>,
            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
            UnionHeapNumberBigInt,
            UnionHeapNumberFixedArrayBase,
        >((*this).object)
    }

    #[inline]
    pub unsafe fn js_array(this: *const Self) -> Tagged<JSArray> {
        cast::<
            TaggedUnion<UnionHeapNumberFixedArrayBase, TaggedObject>,
            Tagged<JSArray>,
            JSArray,
            UnionHeapNumberFixedArrayBase,
        >((*this).object)
    }

    #[inline]
    pub unsafe fn array_elements(this: *const Self) -> Tagged<FixedArrayBase> {
        cast::<
            TaggedUnion<UnionHeapNumberFixedArrayBase, TaggedObject>,
            Tagged<FixedArrayBase>,
            FixedArrayBase,
            UnionHeapNumberFixedArrayBase,
        >((*this).object)
    }

    #[inline]
    pub unsafe fn js_object(this: *const Self) -> Tagged<JSObject> {
        cast::<
            TaggedUnion<UnionHeapNumberFixedArrayBase, TaggedObject>,
            Tagged<JSObject>,
            JSObject,
            UnionHeapNumberFixedArrayBase,
        >((*this).object)
    }

    #[inline]
    pub unsafe fn object_key(this: *const Self) -> Tagged<String> {
        cast::<
            TaggedUnion<UnionHeapNumberFixedArrayBase, TaggedObject>,
            Tagged<String>,
            String,
            UnionHeapNumberFixedArrayBase,
        >((*this).object)
    }

    #[inline]
    pub unsafe fn array_index(this: *const Self) -> u32 { (*(*this).js_array_value()).index }

    #[inline]
    pub unsafe fn array_length(this: *const Self) -> u32 { (*(*this).js_array_value()).length }

    #[inline]
    pub unsafe fn object_descriptor_idx(this: *const Self) -> u16 { (*(*this).js_object_value()).descriptor_idx }

    #[inline]
    pub unsafe fn object_nof_descriptors(this: *const Self) -> u16 { (*(*this).js_object_value()).nof_descriptors }

    #[inline]
    pub unsafe fn object_in_object_properties(this: *const Self) -> u8 {
        (*(*this).js_object_value()).in_object_properties
    }

    #[inline]
    pub unsafe fn object_in_object_properties_start(this: *const Self) -> u8 {
        (*(*this).js_object_value()).in_object_properties_start
    }

    #[inline]
    pub unsafe fn object_descriptors(this: *const Self) -> Tagged<DescriptorArray> {
        (*(*this).js_object_value()).descriptors
    }

    #[inline]
    pub unsafe fn object_key_comma(this: *const Self) -> bool { (*(*this).object_key_value()).comma }

    #[inline]
    pub unsafe fn with_index(
        type_: ContinuationRecordType,
        obj: TaggedUnion<UnionHeapNumberFixedArrayBase, TaggedObject>,
        index: u32,
        length: u32,
    ) -> Self {
        let mut this = Self { type_, object: obj, bytes: [0; 2] };
        *this.js_array_value() = ContinuationRecordStruct { index, length };
        this
    }

    #[inline]
    pub unsafe fn with_descriptor_idx(
        type_: ContinuationRecordType,
        obj: TaggedUnion<UnionHeapNumberFixedArrayBase, TaggedObject>,
        descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
    ) -> Self {
        let mut this = Self { type_, object: obj, bytes: [0; 2] };
        *this.js_object_value() = ContinuationRecordStruct_2 {
            descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
        };
        this
    }

    #[inline]
    pub unsafe fn new(
        type_: ContinuationRecordType,
        obj: TaggedUnion<UnionHeapNumberFixedArrayBase, TaggedObject>,
        comma: bool,
    ) -> Self {
        let mut this = Self { type_, object: obj, bytes: [0; 2] };
        *this.object_key_value() = ContinuationRecordStruct_3 { comma };
        this
    }

    #[inline]
    pub unsafe fn continuation_type_from_result(result: FastJsonStringifierResult) -> ContinuationRecordType {
        const { assert!(FastJsonStringifierResult::JS_OBJECT as i32 - 1 == ContinuationRecordType::Object as i32) };
        const { assert!(FastJsonStringifierResult::JS_ARRAY as i32 - 1 == ContinuationRecordType::Array as i32) };
        ContinuationRecordType::type_((result as i32).wrapping_sub(1) as u32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifier<Char> {
    pub isolate: *mut Isolate,
    pub buffer: OutBuffer<Char>,
    pub stack: SmallVector<ContinuationRecord, 16>,
    pub initial_jsobject_proto: TaggedHeapObject,
    pub initial_jsarray_proto: TaggedHeapObject,
}

impl<Char: Copy> FastJsonStringifier<Char> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<ContinuationRecord, 16>>::destroy(&raw mut (*this).stack);
        OutBuffer::<Char>::destroy(&raw mut (*this).buffer);
    }

    #[inline]
    pub unsafe fn result_length(this: *const Self) -> usize { OutBuffer::<Char>::length(&raw const (*this).buffer) }

    #[inline]
    pub unsafe fn copy_result_to<DstChar: Copy>(this: *mut Self, out_buffer: *mut DstChar)
    where
        *mut DstChar: CopyChars<Char>,
    {
        OutBuffer::<Char>::copy_to::<DstChar>(&raw mut (*this).buffer, out_buffer);
    }

    #[inline(always)]
    pub unsafe fn separator_unchecked(this: *mut Self, comma: bool)
    where
        OutBuffer<Char>: AppendCharacter<i8>,
    {
        if comma {
            Self::append_character_unchecked::<i8>(this, b',' as i8);
        }
    }

    #[inline(always)]
    pub unsafe fn separator(this: *mut Self, comma: bool)
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
    {
        if comma {
            Self::append_character(this, b',' as i8);
        }
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity(this: *mut Self, size: usize) -> bool
    where
        OutBuffer<Char>: Extend,
    {
        OutBuffer::<Char>::ensure_capacity(&raw mut (*this).buffer, size)
    }

    #[inline(always)]
    pub unsafe fn append_character_unchecked<SrcChar: Copy>(this: *mut Self, c: SrcChar)
    where
        OutBuffer<Char>: AppendCharacter<SrcChar>,
    {
        <OutBuffer<Char> as AppendCharacter<SrcChar>>::append_character(&raw mut (*this).buffer, c);
    }

    #[inline(always)]
    pub unsafe fn append_character(this: *mut Self, c: i8)
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
    {
        Self::ensure_capacity(this, 1);
        Self::append_character_unchecked::<i8>(this, c);
    }

    #[inline(always)]
    pub unsafe fn append_c_string_literal_unchecked<const N: usize>(this: *mut Self, literal: *const [i8; N])
    where
        *mut Char: CopyChars<u8>,
    {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        let chars = literal as *const u8;
        OutBuffer::<Char>::append::<u8>(&raw mut (*this).buffer, chars, length);
    }

    #[inline(always)]
    pub unsafe fn append_c_string_literal<const N: usize>(this: *mut Self, literal: *const [i8; N])
    where
        OutBuffer<Char>: Extend,
        *mut Char: CopyChars<u8>,
    {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        Self::ensure_capacity(this, length);
        Self::append_c_string_literal_unchecked::<N>(this, literal);
    }

    #[inline(always)]
    pub unsafe fn append_c_string_unchecked_with_len(this: *mut Self, chars: *const i8, len: usize)
    where
        *mut Char: CopyChars<u8>,
    {
        OutBuffer::<Char>::append::<u8>(&raw mut (*this).buffer, chars as *const u8, len);
    }

    #[inline(always)]
    pub unsafe fn append_c_string_unchecked(this: *mut Self, chars: *const i8)
    where
        *mut Char: CopyChars<u8>,
    {
        Self::append_c_string_unchecked_with_len(this, chars, rt::strlen(chars));
    }

    #[inline(always)]
    pub unsafe fn append_c_string(this: *mut Self, chars: *const i8, len: usize) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend,
        *mut Char: CopyChars<u8>,
    {
        if !Self::ensure_capacity(this, len) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        Self::append_c_string_unchecked_with_len(this, chars, len);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn append_string(this: *mut Self, str_: basic_string_view<i8, CharTraitsI8>) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend,
        *mut Char: CopyChars<u8>,
    {
        Self::append_c_string(this, str_.data(), str_.length())
    }

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        OutBuffer::<Char>::construct(&raw mut (*this).buffer, Isolate::allocator(isolate));
        <SmallVector<ContinuationRecord, 16>>::construct(&raw mut (*this).stack);
        (*this).initial_jsobject_proto = TaggedHeapObject::new();
        (*this).initial_jsarray_proto = TaggedHeapObject::new();
    }

    #[inline(always)]
    pub unsafe fn serialize_smi(this: *mut Self, object: TaggedSmi)
    where
        OutBuffer<Char>: Extend,
        *mut Char: CopyChars<u8>,
    {
        // sizeof(string) includes \0.
        rt::local!(chars, [i8; 11]);
        let buffer =
            Vector::<i8>::with_data(chars as *mut i8, FAST_JSON_STRINGIFIER_SERIALIZE_SMI_BUFFER_SIZE as usize);
        let str_ = int_to_string_view(object.value(), buffer);
        Self::append_string(this, str_);
    }

    pub unsafe fn serialize_double(this: *mut Self, number: f64)
    where
        OutBuffer<Char>: Extend,
        *mut Char: CopyChars<u8>,
    {
        if isinf_f64(number) || isnan_f64(number) {
            Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
            return;
        }
        rt::local!(chars, [i8; 100]);
        let buffer =
            Vector::<i8>::with_data(chars as *mut i8, FAST_JSON_STRINGIFIER_SERIALIZE_DOUBLE_BUFFER_SIZE as usize);
        let str_ = double_to_string_view(number, buffer);
        Self::append_string(this, str_);
    }

    pub unsafe fn serialize_object_key_no_escaping_2<StringT: Copy, T: Copy, U: Copy, const N: usize>(
        this: *mut Self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult
    where
        StringT: GetChars_2<T>,
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        Self: AppendStringSimd<T> + AppendEscapedChar<T>,
        U: NeedsEscape<T>,
        T: DoNotEscape,
        *mut Char: CopyChars<T>,
    {
        let string = cast::<Tagged<String>, Tagged<StringT>, StringT, String>(obj);
        let chars = <StringT as GetChars_2<T>>::get_chars(string.arrow());
        let length = String::length(string.arrow() as *const String);
        let mut max_length = max_escaped_string_length(length as usize);
        max_length = max_length.wrapping_add(4);
        if !Self::ensure_capacity(this, max_length) {
            return FastJsonStringifierObjectKeyResult::SlowPath;
        }
        Self::separator_unchecked(this, comma);
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        let mut result = FastJsonStringifierObjectKeyResult::Success;
        let needs_escaping = Self::append_string_chars::<T, U, N>(this, chars, length as usize, no_gc);
        result = if size_of::<T>() == 1 && !needs_escaping {
            FastJsonStringifierObjectKeyResult::Success
        } else {
            FastJsonStringifierObjectKeyResult::SlowKey
        };
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        Self::append_character_unchecked::<i8>(this, b':' as i8);
        result
    }

    pub unsafe fn serialize_object_key_no_escaping_no_escaping<StringT: Copy, T: Copy>(
        this: *mut Self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult
    where
        StringT: GetChars_2<T>,
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        *mut Char: CopyChars<T>,
    {
        let string = cast::<Tagged<String>, Tagged<StringT>, StringT, String>(obj);
        let chars = <StringT as GetChars_2<T>>::get_chars(string.arrow());
        let length = String::length(string.arrow() as *const String);
        let mut max_length = length as usize;
        max_length = max_length.wrapping_add(4);
        if !Self::ensure_capacity(this, max_length) {
            return FastJsonStringifierObjectKeyResult::SlowPath;
        }
        Self::separator_unchecked(this, comma);
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        let mut result = FastJsonStringifierObjectKeyResult::Success;
        Self::append_string_no_escapes::<T>(this, chars, length as usize, *no_gc);
        result = FastJsonStringifierObjectKeyResult::Success;
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        Self::append_character_unchecked::<i8>(this, b':' as i8);
        result
    }

    pub unsafe fn serialize_object_key_no_escaping_no_no_escaping<StringT: Copy, T: Copy, U: Copy, const N: usize>(
        this: *mut Self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult
    where
        StringT: GetChars<T>,
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        Self: AppendStringSimd<T> + AppendEscapedChar<T>,
        U: NeedsEscape<T>,
        T: DoNotEscape,
        *mut Char: CopyChars<T>,
    {
        let string = cast::<Tagged<String>, Tagged<StringT>, StringT, String>(obj);
        let chars: *const T = <StringT as GetChars<T>>::get_chars(string.arrow(), *no_gc);
        let length = String::length(string.arrow() as *const String);
        let mut max_length = max_escaped_string_length(length as usize);
        max_length = max_length.wrapping_add(4);
        if !Self::ensure_capacity(this, max_length) {
            return FastJsonStringifierObjectKeyResult::SlowPath;
        }
        Self::separator_unchecked(this, comma);
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        let mut result = FastJsonStringifierObjectKeyResult::Success;
        let needs_escaping = Self::append_string_chars::<T, U, N>(this, chars, length as usize, no_gc);
        result = if size_of::<T>() == 1 && !needs_escaping {
            FastJsonStringifierObjectKeyResult::Success
        } else {
            FastJsonStringifierObjectKeyResult::SlowKey
        };
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        Self::append_character_unchecked::<i8>(this, b':' as i8);
        result
    }

    pub unsafe fn serialize_object_key_no_escaping_no_escaping_2<StringT: Copy, T: Copy>(
        this: *mut Self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult
    where
        StringT: GetChars<T>,
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        *mut Char: CopyChars<T>,
    {
        let string = cast::<Tagged<String>, Tagged<StringT>, StringT, String>(obj);
        let chars: *const T = <StringT as GetChars<T>>::get_chars(string.arrow(), *no_gc);
        let length = String::length(string.arrow() as *const String);
        let mut max_length = length as usize;
        max_length = max_length.wrapping_add(4);
        if !Self::ensure_capacity(this, max_length) {
            return FastJsonStringifierObjectKeyResult::SlowPath;
        }
        Self::separator_unchecked(this, comma);
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        let mut result = FastJsonStringifierObjectKeyResult::Success;
        Self::append_string_no_escapes::<T>(this, chars, length as usize, *no_gc);
        result = FastJsonStringifierObjectKeyResult::Success;
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        Self::append_character_unchecked::<i8>(this, b':' as i8);
        result
    }

    #[inline(always)]
    pub unsafe fn serialize_string<StringT: Copy, T: Copy, U: Copy, const N: usize>(
        this: *mut Self,
        obj: TaggedHeapObject,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult
    where
        StringT: GetChars_2<T>,
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        Self: AppendStringSimd<T> + AppendEscapedChar<T>,
        U: NeedsEscape<T>,
        T: DoNotEscape,
        *mut Char: CopyChars<T>,
    {
        let string = cast::<TaggedHeapObject, Tagged<StringT>, StringT, HeapObject>(obj);
        let chars = <StringT as GetChars_2<T>>::get_chars(string.arrow());
        let length = String::length(string.arrow() as *const String);
        // 2x double quote
        let max_length = max_escaped_string_length(length as usize).wrapping_add(2);
        if !Self::ensure_capacity(this, max_length) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        Self::append_string_chars::<T, U, N>(this, chars, length as usize, no_gc);
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_string_3<StringT: Copy, T: Copy, U: Copy, const N: usize>(
        this: *mut Self,
        obj: TaggedHeapObject,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult
    where
        StringT: GetChars<T>,
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        Self: AppendStringSimd<T> + AppendEscapedChar<T>,
        U: NeedsEscape<T>,
        T: DoNotEscape,
        *mut Char: CopyChars<T>,
    {
        let string = cast::<TaggedHeapObject, Tagged<StringT>, StringT, HeapObject>(obj);
        let chars: *const T = <StringT as GetChars<T>>::get_chars(string.arrow(), *no_gc);
        let length = String::length(string.arrow() as *const String);
        // 2x double quote
        let max_length = max_escaped_string_length(length as usize).wrapping_add(2);
        if !Self::ensure_capacity(this, max_length) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        Self::append_string_chars::<T, U, N>(this, chars, length as usize, no_gc);
        Self::append_character_unchecked::<i8>(this, b'"' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(never)]
    pub unsafe fn serialize_js_primitive_wrapper(
        this: *mut Self,
        obj: Tagged<JSPrimitiveWrapper>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        *mut Char: CopyChars<u8>,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure<Char>: Call,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<Char>: Call_2,
    {
        // TODO(pthier): Consider extending IsStringWrapperToPrimitive to also cover
        // toString() and all JSPrimitiveWrappers to avoid some of the checks here.
        if may_have_interesting_properties(
            (*this).isolate,
            <Tagged<JSReceiver>>::from_tagged::<JSPrimitiveWrapper>(obj),
        ) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        let raw = JSPrimitiveWrapper::value(obj.arrow());
        if is_symbol(raw.base) {
            // Symbol object wrapper is treated as a regular object.
            let map = HeapObject::map(obj.arrow() as *const HeapObject);
            // Check that object has no own properties.
            if !JSReceiver::has_fast_properties(obj.arrow() as *const JSReceiver) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            if Map::number_of_own_descriptors(map.arrow()) != 0 {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            // Check that object has no elements.
            let roots = ReadOnlyRoots::from_isolate((*this).isolate);
            let elements = JSObject::elements(obj.arrow() as *const JSObject);
            if elements.base.base.ne(roots.empty_fixed_array().base.base.base)
                && elements.base.base.ne(roots.empty_slow_element_dictionary().base.base.base)
            {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            Self::append_c_string_literal::<3>(this, rt::literal(b"{}\0"));
            return FastJsonStringifierResult::SUCCESS;
        } else if is_string(raw.base) {
            if !Protectors::is_string_wrapper_to_primitive_intact((*this).isolate) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            // We only fetch data properties in get_builtin, but GCMole doesn't know
            // that and assumes GCs can happen.
            // Check that toString() on the prototype chain is the expected builtin.
            if get_builtin(
                (*this).isolate,
                <Tagged<JSObject>>::from_tagged::<JSPrimitiveWrapper>(obj),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::to_string_string::<
                    Isolate,
                >(Isolate::factory(
                    (*this).isolate,
                )
                    as *mut FactoryBase<Factory>)),
            ) != builtin::StringPrototypeToString
            {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            let mut string = cast::<
                TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                Tagged<String>,
                String,
                UnionHeapNumberBigInt,
            >(raw);
            loop {
                let result = String::dispatch_to_specific_type::<
                    OverloadSerializeJSPrimitiveWrapperClosure<
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<Char>,
                    >,
                    FastJsonStringifierResult,
                >(
                    string.arrow(),
                    &mut OverloadSerializeJSPrimitiveWrapperClosure::<
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<Char>,
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<Char>,
                    >::new(
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3::<Char> { no_gc, this_: this },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure::<Char> { no_gc, this_: this },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6::<Char> { no_gc, this_: this },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2::<Char> { no_gc, this_: this },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7::<Char> {
                            string: &raw mut string,
                            _of: std::marker::PhantomData,
                        },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4::<Char> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5::<Char> {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
                if !matches!(result, FastJsonStringifierResult::UNDEFINED) {
                    return result;
                }
            }
        } else if is_number(raw.base) {
            // We only fetch data properties in get_builtin, but GCMole doesn't know
            // that and assumes GCs can happen.
            // Check that valueOf() on the prototype chain is the expected builtin.
            if get_builtin(
                (*this).isolate,
                <Tagged<JSObject>>::from_tagged::<JSPrimitiveWrapper>(obj),
                DirectHandle::<Name>::from_handle_internalized_string(
                    FactoryBase::<Factory>::value_of_string::<Isolate>(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            ) != builtin::NumberPrototypeValueOf
            {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            if is_smi_object(raw.base) {
                Self::serialize_smi(
                    this,
                    cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, TaggedSmi, Smi, UnionHeapNumberBigInt>(
                        raw,
                    ),
                );
                return FastJsonStringifierResult::SUCCESS;
            }
            Self::serialize_double(
                this,
                HeapNumber::value(
                    cast::<
                        TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                        Tagged<HeapNumber>,
                        HeapNumber,
                        UnionHeapNumberBigInt,
                    >(raw)
                    .arrow(),
                ),
            );
            return FastJsonStringifierResult::SUCCESS;
        } else if is_boolean(raw.base) {
            if is_true_object(raw.base) {
                Self::append_c_string_literal::<5>(this, rt::literal(b"true\0"));
            } else {
                Self::append_c_string_literal::<6>(this, rt::literal(b"false\0"));
            }
            return FastJsonStringifierResult::SUCCESS;
        } else if heap_object::is_bigint(raw.base) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn serialize_js_object(
        this: *mut Self,
        obj: Tagged<JSObject>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        Self: ResumeJsObject_3 + ResumeJsObject + ResumeJsObject_2,
    {
        let map = HeapObject::map(obj.arrow() as *const HeapObject);
        if !can_fast_serialize_js_object_fast_path(obj, (*this).initial_jsobject_proto, map, (*this).isolate) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        Self::append_character(this, b'{' as i8);
        let nof_descriptors = Map::number_of_own_descriptors(map.arrow()) as u16;
        let in_object_properties = Map::get_in_object_properties(map.arrow()) as u8;
        let in_object_properties_start = Map::get_in_object_properties_start_in_words(map.arrow());
        let descriptors = Map::instance_descriptors(map.arrow());
        let fast_iterable_state = DescriptorArray::fast_iterable(descriptors.arrow());
        match fast_iterable_state {
            FastIterableState::Unknown => <Self as ResumeJsObject_3>::resume_js_object(
                this,
                obj,
                0,
                nof_descriptors,
                in_object_properties,
                in_object_properties_start,
                descriptors,
                false,
                no_gc,
            ),
            FastIterableState::JsonFast => <Self as ResumeJsObject>::resume_js_object(
                this,
                obj,
                0,
                nof_descriptors,
                in_object_properties,
                in_object_properties_start,
                descriptors,
                false,
                no_gc,
            ),
            FastIterableState::JsonSlow => <Self as ResumeJsObject_2>::resume_js_object(
                this,
                obj,
                0,
                nof_descriptors,
                in_object_properties,
                in_object_properties_start,
                descriptors,
                false,
                no_gc,
            ),
        }
    }

    pub unsafe fn serialize_js_array(this: *mut Self, array: Tagged<JSArray>) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        *mut Char: CopyChars<u8>,
        Self: SerializeFixedArrayElement<FixedArray, { ElementsKind::PACKED_ELEMENTS as u8 }, true>
            + SerializeFixedArrayElement<FixedArray, { ElementsKind::PACKED_ELEMENTS as u8 }, false>
            + SerializeFixedArrayElement<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }, true>
            + SerializeFixedArrayElement<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }, false>,
    {
        if !can_fast_serialize_js_array_fast_path(array, (*this).initial_jsarray_proto, (*this).isolate) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        Self::append_character(this, b'[' as i8);
        let length: u32 = rt::f64_to_u32(Object::number_value(JSArray::length(array.arrow())));
        let elements = JSObject::elements(array.arrow() as *const JSObject);
        match JSObject::get_elements_kind(array.arrow() as *const JSObject) {
            ElementsKind::PACKED_SMI_ELEMENTS => {
                if length > ARRAY_INTERRUPT_LENGTH {
                    Self::serialize_fixed_array_with_interrupt_check::<
                        FixedArray,
                        { ElementsKind::PACKED_SMI_ELEMENTS as u8 },
                    >(this, elements, 0, length)
                } else {
                    Self::serialize_fixed_array::<FixedArray, { ElementsKind::PACKED_SMI_ELEMENTS as u8 }>(
                        this, elements, 0, length,
                    )
                }
            }
            ElementsKind::PACKED_ELEMENTS => {
                if length > ARRAY_INTERRUPT_LENGTH {
                    Self::serialize_fixed_array_with_interrupt_check::<
                        FixedArray,
                        { ElementsKind::PACKED_ELEMENTS as u8 },
                    >(this, elements, 0, length)
                } else {
                    Self::serialize_fixed_array::<FixedArray, { ElementsKind::PACKED_ELEMENTS as u8 }>(
                        this, elements, 0, length,
                    )
                }
            }
            ElementsKind::PACKED_DOUBLE_ELEMENTS => {
                if length > ARRAY_INTERRUPT_LENGTH {
                    Self::serialize_fixed_array_with_interrupt_check::<
                        FixedDoubleArray,
                        { ElementsKind::PACKED_DOUBLE_ELEMENTS as u8 },
                    >(this, elements, 0, length)
                } else {
                    Self::serialize_fixed_array::<FixedDoubleArray, { ElementsKind::PACKED_DOUBLE_ELEMENTS as u8 }>(
                        this, elements, 0, length,
                    )
                }
            }
            ElementsKind::HOLEY_SMI_ELEMENTS => {
                if !Protectors::is_no_elements_intact((*this).isolate) {
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                if length > ARRAY_INTERRUPT_LENGTH {
                    Self::serialize_fixed_array_with_interrupt_check::<
                        FixedArray,
                        { ElementsKind::HOLEY_SMI_ELEMENTS as u8 },
                    >(this, elements, 0, length)
                } else {
                    Self::serialize_fixed_array::<FixedArray, { ElementsKind::HOLEY_SMI_ELEMENTS as u8 }>(
                        this, elements, 0, length,
                    )
                }
            }
            ElementsKind::HOLEY_ELEMENTS => {
                if !Protectors::is_no_elements_intact((*this).isolate) {
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                if length > ARRAY_INTERRUPT_LENGTH {
                    Self::serialize_fixed_array_with_interrupt_check::<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }>(
                        this, elements, 0, length,
                    )
                } else {
                    Self::serialize_fixed_array::<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }>(
                        this, elements, 0, length,
                    )
                }
            }
            ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                if !Protectors::is_no_elements_intact((*this).isolate) {
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                if length > ARRAY_INTERRUPT_LENGTH {
                    Self::serialize_fixed_array_with_interrupt_check::<
                        FixedDoubleArray,
                        { ElementsKind::HOLEY_DOUBLE_ELEMENTS as u8 },
                    >(this, elements, 0, length)
                } else {
                    Self::serialize_fixed_array::<FixedDoubleArray, { ElementsKind::HOLEY_DOUBLE_ELEMENTS as u8 }>(
                        this, elements, 0, length,
                    )
                }
            }
            _ => FastJsonStringifierResult::SLOW_PATH,
        }
    }

    pub unsafe fn serialize_fixed_array_with_interrupt_check<T: Copy, const KIND: u8>(
        this: *mut Self,
        elements: Tagged<FixedArrayBase>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult
    where
        Self: SerializeFixedArrayElement<T, KIND, true>,
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
    {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate);
        let mut limit = length.min(start_index.wrapping_add(ARRAY_INTERRUPT_LENGTH));
        // GCMole doesn't handle NoGC interrupts correctly.
        let mut i = start_index;
        loop {
            while i < limit {
                let result = <Self as SerializeFixedArrayElement<T, KIND, true>>::serialize_fixed_array_element(
                    this,
                    cast::<Tagged<FixedArrayBase>, Tagged<T>, T, FixedArrayBase>(elements),
                    i,
                    length,
                );
                if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                    return result;
                }
                i += 1;
            }
            if i >= length {
                Self::append_character(this, b']' as i8);
                return FastJsonStringifierResult::SUCCESS;
            }
            limit = length.min(limit.wrapping_add(ARRAY_INTERRUPT_LENGTH));
            // A TerminationException can actually trigger a GC when allocating the
            // message object. We don't touch any of the heap objects after we
            // encountered an exception, so this is fine.
            if StackLimitCheck::interrupt_requested(&raw mut interrupt_check, InterruptLevel::AnyEffect)
                && is_exception_hole_object(StackGuard::handle_interrupts(
                    Isolate::stack_guard((*this).isolate),
                    InterruptLevel::NoGC,
                ))
            {
                return FastJsonStringifierResult::EXCEPTION;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array<T: Copy, const KIND: u8>(
        this: *mut Self,
        elements: Tagged<FixedArrayBase>,
        start_index: u32,
        length: u32,
    ) -> FastJsonStringifierResult
    where
        Self: SerializeFixedArrayElement<T, KIND, false>,
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
    {
        for i in start_index..length {
            let result = <Self as SerializeFixedArrayElement<T, KIND, false>>::serialize_fixed_array_element(
                this,
                cast::<Tagged<FixedArrayBase>, Tagged<T>, T, FixedArrayBase>(elements),
                i,
                length,
            );
            if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                return result;
            }
        }
        Self::append_character(this, b']' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedDoubleArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        *mut Char: CopyChars<u8>,
    {
        if FixedDoubleArray::is_the_hole_isolate(elements.arrow(), (*this).isolate, i) {
            // "null" + optional comma
            if !Self::ensure_capacity(this, 5) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            Self::separator_unchecked(this, i > 0);
            Self::append_c_string_literal_unchecked::<5>(this, rt::literal(b"null\0"));
            return FastJsonStringifierResult::SUCCESS;
        }
        Self::separator(this, i > 0);
        Self::serialize_double(this, FixedDoubleArray::get_scalar(elements.arrow(), i));
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_holey_smi_elements(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        *mut Char: CopyChars<u8>,
    {
        if FixedArray::is_the_hole(elements.arrow(), (*this).isolate, i) {
            // "null" + optional comma
            if !Self::ensure_capacity(this, 5) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            Self::separator_unchecked(this, i > 0);
            Self::append_c_string_literal_unchecked::<5>(this, rt::literal(b"null\0"));
            return FastJsonStringifierResult::SUCCESS;
        }
        Self::separator(this, i > 0);
        Self::serialize_smi(
            this,
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )),
        );
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_packed_double_elements(
        this: *mut Self,
        elements: Tagged<FixedDoubleArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        *mut Char: CopyChars<u8>,
    {
        Self::separator(this, i > 0);
        Self::serialize_double(this, FixedDoubleArray::get_scalar(elements.arrow(), i));
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_packed_smi_elements(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        *mut Char: CopyChars<u8>,
    {
        Self::separator(this, i > 0);
        Self::serialize_smi(
            this,
            cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )),
        );
        FastJsonStringifierResult::SUCCESS
    }

    pub unsafe fn serialize_object_continuation_record(
        this: *mut Self,
        mut cont: ContinuationRecord,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        Self: ResumeJsObject_3
            + ResumeJsObject
            + ResumeJsObject_2
            + SerializeFixedArrayElement<FixedArray, { ElementsKind::PACKED_ELEMENTS as u8 }, true>
            + SerializeFixedArrayElement<FixedArray, { ElementsKind::PACKED_ELEMENTS as u8 }, false>
            + SerializeFixedArrayElement<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }, true>
            + SerializeFixedArrayElement<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }, false>,
        *mut Char: CopyChars<u8>,
    {
        // GCMole doesn't handle NoGC interrupts correctly.
        let mut interrupt_budget = GLOBAL_INTERRUPT_BUDGET;
        let mut result = FastJsonStringifierResult::SUCCESS;
        loop {
            interrupt_budget = interrupt_budget.wrapping_sub(1);
            if interrupt_budget == 0 {
                result = Self::handle_interrupt_and_check_cycle(this);
                if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                    return result;
                }
                interrupt_budget = GLOBAL_INTERRUPT_BUDGET;
            }
            match ContinuationRecord::type_(&raw const cont) {
                ContinuationRecordType::Object => {
                    result = Self::serialize_js_object(this, ContinuationRecord::js_object(&raw const cont), no_gc);
                }
                ContinuationRecordType::ObjectResume_Uninitialized => {
                    result = <Self as ResumeJsObject_3>::resume_js_object(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        ContinuationRecord::object_descriptor_idx(&raw const cont),
                        ContinuationRecord::object_nof_descriptors(&raw const cont),
                        ContinuationRecord::object_in_object_properties(&raw const cont),
                        ContinuationRecord::object_in_object_properties_start(&raw const cont),
                        ContinuationRecord::object_descriptors(&raw const cont),
                        true,
                        no_gc,
                    );
                }
                ContinuationRecordType::ObjectResume_FastIterable => {
                    result = <Self as ResumeJsObject>::resume_js_object(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        ContinuationRecord::object_descriptor_idx(&raw const cont),
                        ContinuationRecord::object_nof_descriptors(&raw const cont),
                        ContinuationRecord::object_in_object_properties(&raw const cont),
                        ContinuationRecord::object_in_object_properties_start(&raw const cont),
                        ContinuationRecord::object_descriptors(&raw const cont),
                        true,
                        no_gc,
                    );
                }
                ContinuationRecordType::ObjectResume_SlowIterable => {
                    result = <Self as ResumeJsObject_2>::resume_js_object(
                        this,
                        ContinuationRecord::js_object(&raw const cont),
                        ContinuationRecord::object_descriptor_idx(&raw const cont),
                        ContinuationRecord::object_nof_descriptors(&raw const cont),
                        ContinuationRecord::object_in_object_properties(&raw const cont),
                        ContinuationRecord::object_in_object_properties_start(&raw const cont),
                        ContinuationRecord::object_descriptors(&raw const cont),
                        true,
                        no_gc,
                    );
                }
                ContinuationRecordType::Array => {
                    result = Self::serialize_js_array(this, ContinuationRecord::js_array(&raw const cont));
                }
                ContinuationRecordType::ArrayResume => {
                    result = Self::serialize_fixed_array::<FixedArray, { ElementsKind::PACKED_ELEMENTS as u8 }>(
                        this,
                        ContinuationRecord::array_elements(&raw const cont),
                        ContinuationRecord::array_index(&raw const cont),
                        ContinuationRecord::array_length(&raw const cont),
                    );
                }
                ContinuationRecordType::ArrayResume_Holey => {
                    result = Self::serialize_fixed_array::<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }>(
                        this,
                        ContinuationRecord::array_elements(&raw const cont),
                        ContinuationRecord::array_index(&raw const cont),
                        ContinuationRecord::array_length(&raw const cont),
                    );
                }
                ContinuationRecordType::ArrayResume_WithInterrupts => {
                    result = Self::serialize_fixed_array_with_interrupt_check::<
                        FixedArray,
                        { ElementsKind::PACKED_ELEMENTS as u8 },
                    >(
                        this,
                        ContinuationRecord::array_elements(&raw const cont),
                        ContinuationRecord::array_index(&raw const cont),
                        ContinuationRecord::array_length(&raw const cont),
                    );
                }
                ContinuationRecordType::ArrayResume_Holey_WithInterrupts => {
                    result = Self::serialize_fixed_array_with_interrupt_check::<
                        FixedArray,
                        { ElementsKind::HOLEY_ELEMENTS as u8 },
                    >(
                        this,
                        ContinuationRecord::array_elements(&raw const cont),
                        ContinuationRecord::array_index(&raw const cont),
                        ContinuationRecord::array_length(&raw const cont),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
            if result as i32 > FastJsonStringifierResult::JS_ARRAY as i32 {
                return result;
            }
            if <SmallVector<ContinuationRecord, 16>>::empty(&raw const (*this).stack) {
                return FastJsonStringifierResult::SUCCESS;
            }
            cont = *<SmallVector<ContinuationRecord, 16>>::back(&raw mut (*this).stack);
            <SmallVector<ContinuationRecord, 16>>::pop_back(&raw mut (*this).stack, 1);
        }
    }

    #[inline(never)]
    pub unsafe fn handle_interrupt_and_check_cycle(this: *mut Self) -> FastJsonStringifierResult {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate);
        // A TerminationException can actually trigger a GC when allocating the
        // message object. We don't touch any of the heap objects after we
        // encountered an exception, so this is fine.
        if StackLimitCheck::interrupt_requested(&raw mut interrupt_check, InterruptLevel::AnyEffect)
            && is_exception_hole_object(StackGuard::handle_interrupts(
                Isolate::stack_guard((*this).isolate),
                InterruptLevel::NoGC,
            ))
        {
            return FastJsonStringifierResult::EXCEPTION;
        }
        if Self::check_cycle(this) {
            // TODO(pthier): Construct exception message on fast-path and avoid falling
            // back to slow path just to handle the exception.
            return FastJsonStringifierResult::SLOW_PATH;
        }
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(never)]
    pub unsafe fn check_cycle(this: *mut Self) -> bool {
        rt::scoped!(UnorderedSetUsize, set = UnorderedSetUsize::new());
        let mut i: u32 = 0;
        while (i as usize) < <SmallVector<ContinuationRecord, 16>>::size(&raw const (*this).stack) {
            'next: {
                let rec = *<SmallVector<ContinuationRecord, 16>>::index(&raw mut (*this).stack, i as usize);
                if matches!(ContinuationRecord::type_(&raw const rec), ContinuationRecordType::ObjectKey)
                    || matches!(ContinuationRecord::type_(&raw const rec), ContinuationRecordType::SimpleObject)
                {
                    break 'next;
                }
                let obj = ContinuationRecord::object(&raw const rec).base;
                if ne_hash_const_iterator::<usize, usize>(
                    UnorderedSetUsize::find(&raw mut set, &obj.base.ptr()),
                    UnorderedSetUsize::end(&raw mut set),
                ) {
                    return true;
                }
                UnorderedSetUsize::insert(&raw mut set, &mut obj.base.ptr());
            }
            i = i.wrapping_add(1);
        }
        false
    }

    #[inline(always)]
    pub unsafe fn append_string_chars<SrcChar: Copy, T: Copy, const N: usize>(
        this: *mut Self,
        chars: *const SrcChar,
        length: usize,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool
    where
        Self: AppendStringSimd<SrcChar> + AppendEscapedChar<SrcChar>,
        T: NeedsEscape<SrcChar>,
        SrcChar: DoNotEscape,
        *mut Char: CopyChars<SrcChar>,
    {
        let use_simd_length_threshold = (32 / size_of::<SrcChar>()) as i32;
        if length >= use_simd_length_threshold as usize {
            return <Self as AppendStringSimd<SrcChar>>::append_string_simd(this, chars, length, no_gc);
        }
        Self::append_string_swar::<SrcChar, T, N>(this, chars, length, 0, 0, no_gc)
    }

    #[inline(always)]
    pub unsafe fn append_string_no_escapes<SrcChar: Copy>(
        this: *mut Self,
        chars: *const SrcChar,
        length: usize,
        no_gc: PerThreadAssertScopeEmpty<false>,
    ) where
        *mut Char: CopyChars<SrcChar>,
    {
        OutBuffer::<Char>::append::<SrcChar>(&raw mut (*this).buffer, chars, length);
    }

    #[inline(always)]
    pub unsafe fn append_escaped_char(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        i: usize,
        uncopied_src_index: usize,
    ) -> usize
    where
        *mut Char: CopyChars<u8>,
    {
        let c = *chars.add(i);
        OutBuffer::<Char>::append::<u8>(
            &raw mut (*this).buffer,
            chars.add(uncopied_src_index),
            i.wrapping_sub(uncopied_src_index),
        );
        let _cmp = cmp_lt_impl_lhs::<u8>(c, 0x60);
        rt::check!(_cmp, v8_fatal, c"c < 0x60");
        Self::append_c_string_unchecked(
            this,
            (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
        );
        1
    }

    pub unsafe fn append_string_scalar<SrcChar: Copy>(
        this: *mut Self,
        chars: *const SrcChar,
        length: usize,
        start: usize,
        mut uncopied_src_index: usize,
        no_gc: PerThreadAssertScopeEmpty<false>,
    ) -> bool
    where
        SrcChar: DoNotEscape,
        Self: AppendEscapedChar<SrcChar>,
        *mut Char: CopyChars<SrcChar>,
    {
        let mut needs_escaping = false;
        let mut i = start;
        while i < length {
            if <SrcChar as DoNotEscape>::do_not_escape(*chars.add(i)) {
                i += 1;
                continue;
            }
            needs_escaping = true;
            let advance =
                <Self as AppendEscapedChar<SrcChar>>::append_escaped_char(this, chars, length, i, uncopied_src_index);
            i = i.wrapping_add(advance);
            uncopied_src_index = i;
        }
        if uncopied_src_index < length {
            OutBuffer::<Char>::append::<SrcChar>(
                &raw mut (*this).buffer,
                chars.add(uncopied_src_index),
                length.wrapping_sub(uncopied_src_index),
            );
        }
        needs_escaping
    }

    #[inline(always)]
    pub unsafe fn append_string_swar<SrcChar: Copy, T: Copy, const N: usize>(
        this: *mut Self,
        chars: *const SrcChar,
        length: usize,
        start: usize,
        uncopied_src_index: usize,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool
    where
        T: NeedsEscape<SrcChar>,
        SrcChar: DoNotEscape,
        Self: AppendEscapedChar<SrcChar>,
        *mut Char: CopyChars<SrcChar>,
    {
        let mut i = start;
        while i.wrapping_add(size_of::<T>() / size_of::<SrcChar>() - 1) < length {
            let packed = read_unaligned_value::<T>(chars.add(i) as usize);
            if <T as NeedsEscape<SrcChar>>::needs_escape(packed) {
                return Self::append_string_scalar::<SrcChar>(this, chars, length, i, uncopied_src_index, *no_gc);
            }
            i = i.wrapping_add(N);
        }
        if i < length {
            if length.wrapping_sub(uncopied_src_index) >= N {
                let tail = read_unaligned_value::<T>(chars.add(length).offset((N as isize).wrapping_neg()) as usize);
                if <T as NeedsEscape<SrcChar>>::needs_escape(tail) {
                    return Self::append_string_scalar::<SrcChar>(this, chars, length, i, uncopied_src_index, *no_gc);
                }
            } else {
                while i < length {
                    if !<SrcChar as DoNotEscape>::do_not_escape(*chars.add(i)) {
                        return Self::append_string_scalar::<SrcChar>(
                            this,
                            chars,
                            length,
                            i,
                            uncopied_src_index,
                            *no_gc,
                        );
                    }
                    i += 1;
                }
            }
        }
        if uncopied_src_index < length {
            OutBuffer::<Char>::append::<SrcChar>(
                &raw mut (*this).buffer,
                chars.add(uncopied_src_index),
                length.wrapping_sub(uncopied_src_index),
            );
        }
        false
    }

    #[inline(always)]
    pub unsafe fn append_string_simd(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool
    where
        *mut Char: CopyChars<u8>,
    {
        let mut needs_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut block = chars;
        let end = chars.add(length);
        let tag = rt::room!(Simd<u8, 16>);
        let mask_0x20 = set_u8(tag, 0x20);
        let mask_0x22 = set_u8(tag, 0x22);
        let mask_0x5c = set_u8(tag, 0x5c);
        while block.add(APPEND_STRING_SIMD_STRIDE_U8 - 1) < end {
            'next: {
                let input = load_u::<u8, 16>(tag, block);
                // TODO(floitsch): use operators for the comparisons when they are available
                // on RISC-V.
                let has_lt_0x20 = lt::<u8, 16>(input, mask_0x20);
                let has_0x22 = eq::<u8, 16>(input, mask_0x22);
                let has_0x5c = eq::<u8, 16>(input, mask_0x5c);
                let result = or_mask128::<u8, 16>(or_mask128::<u8, 16>(has_lt_0x20, has_0x22), has_0x5c);
                // No character that needs escaping found in block.
                if all_false::<u8, 16>(tag, result) {
                    break 'next;
                }
                needs_escaping = true;
                let index = find_known_first_true::<u8, 16>(tag, result);
                let char_index = (rt::ptr_diff(block, chars) as usize).wrapping_add(index);
                let advance = Self::append_escaped_char(this, chars, length, char_index, uncopied_src_index);
                uncopied_src_index = char_index.wrapping_add(advance);
                // Advance to character after the one that was found to need escaping.
                block = block.add(index.wrapping_add(advance));
                // Subtract stride as it will be added again at the beginning of the loop.
                block = block.offset((APPEND_STRING_SIMD_STRIDE_U8 as isize).wrapping_neg());
            }
            block = block.add(APPEND_STRING_SIMD_STRIDE_U8);
        }
        // Handle remaining characters.
        let start_index = rt::ptr_diff(block, chars) as usize;
        Self::append_string_swar::<u8, u32, { APPEND_STRING_SWAR_STRIDE_U8 }>(
            this,
            chars,
            length,
            start_index,
            uncopied_src_index,
            no_gc,
        ) || needs_escaping
    }
}

impl<Char: Copy> Destroy<(), (), (), 0, 0, 0> for FastJsonStringifier<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FastJsonStringifier::<Char>::destroy(this) }
}

impl FastJsonStringifier<u16> {
    #[inline(always)]
    pub unsafe fn append_string_unchecked(this: *mut Self, str_: basic_string_view<i8, CharTraitsI8>) {
        Self::append_c_string_unchecked_with_len(this, str_.data(), str_.length());
    }

    pub unsafe fn try_serialize_simple_object(
        this: *mut Self,
        object: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
    ) -> FastJsonStringifierResult {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        // GCMole doesn't handle NoGC interrupts correctly.
        if is_smi_object(object.base) {
            Self::serialize_smi(
                this,
                cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, TaggedSmi, Smi, UnionHeapNumberBigInt>(object),
            );
            return FastJsonStringifierResult::SUCCESS;
        }
        let obj = cast::<
            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
            TaggedHeapObject,
            HeapObject,
            UnionHeapNumberBigInt,
        >(object);
        let map = HeapObject::map(obj.arrow());
        let instance_type = Map::instance_type(map.arrow());
        match instance_type {
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::SEQ_ONE_BYTE_STRING_TYPE => {
                Self::serialize_string_3::<SeqOneByteString, u8, u32, { APPEND_STRING_SWAR_STRIDE_U8 }>(
                    this,
                    obj,
                    &raw const no_gc,
                )
            }
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => Self::serialize_string::<
                ExternalOneByteString,
                u8,
                u32,
                { APPEND_STRING_SWAR_STRIDE_U8 },
            >(this, obj, &raw const no_gc),
            instance_types::THIN_ONE_BYTE_STRING_TYPE => {
                let actual = <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<TaggedHeapObject, Tagged<ThinString>, ThinString, HeapObject>(obj).arrow(),
                ));
                if is_external_string_heap_object(actual.base) {
                    Self::serialize_string::<ExternalOneByteString, u8, u32, { APPEND_STRING_SWAR_STRIDE_U8 }>(
                        this,
                        actual.base,
                        &raw const no_gc,
                    )
                } else {
                    Self::serialize_string_3::<SeqOneByteString, u8, u32, { APPEND_STRING_SWAR_STRIDE_U8 }>(
                        this,
                        actual.base,
                        &raw const no_gc,
                    )
                }
            }
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE | instance_types::SEQ_TWO_BYTE_STRING_TYPE => {
                Self::serialize_string_3::<SeqTwoByteString, u16, usize, { APPEND_STRING_SWAR_STRIDE_U16 }>(
                    this,
                    obj,
                    &raw const no_gc,
                )
            }
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => Self::serialize_string::<
                ExternalTwoByteString,
                u16,
                usize,
                { APPEND_STRING_SWAR_STRIDE_U16 },
            >(this, obj, &raw const no_gc),
            instance_types::THIN_TWO_BYTE_STRING_TYPE => {
                let actual = <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<TaggedHeapObject, Tagged<ThinString>, ThinString, HeapObject>(obj).arrow(),
                ));
                if is_external_string_heap_object(actual.base) {
                    Self::serialize_string::<ExternalTwoByteString, u16, usize, { APPEND_STRING_SWAR_STRIDE_U16 }>(
                        this,
                        actual.base,
                        &raw const no_gc,
                    )
                } else {
                    Self::serialize_string_3::<SeqTwoByteString, u16, usize, { APPEND_STRING_SWAR_STRIDE_U16 }>(
                        this,
                        actual.base,
                        &raw const no_gc,
                    )
                }
            }
            instance_types::HEAP_NUMBER_TYPE => {
                Self::serialize_double(
                    this,
                    HeapNumber::value(
                        cast::<TaggedHeapObject, Tagged<HeapNumber>, HeapNumber, HeapObject>(obj).arrow(),
                    ),
                );
                FastJsonStringifierResult::SUCCESS
            }
            instance_types::ODDBALL_TYPE => {
                match Oddball::kind(cast::<TaggedHeapObject, Tagged<Oddball>, Oddball, HeapObject>(obj).arrow()) {
                    Oddball::FALSE => {
                        Self::append_c_string_literal::<6>(this, rt::literal(b"false\0"));
                        FastJsonStringifierResult::SUCCESS
                    }
                    Oddball::TRUE => {
                        Self::append_c_string_literal::<5>(this, rt::literal(b"true\0"));
                        FastJsonStringifierResult::SUCCESS
                    }
                    Oddball::NULL => {
                        Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                        FastJsonStringifierResult::SUCCESS
                    }
                    _ => FastJsonStringifierResult::UNDEFINED,
                }
            }
            instance_types::SYMBOL_TYPE => FastJsonStringifierResult::UNDEFINED,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => Self::serialize_js_primitive_wrapper(
                this,
                cast::<TaggedHeapObject, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, HeapObject>(obj),
                &raw const no_gc,
            ),
            instance_types::JS_OBJECT_TYPE => FastJsonStringifierResult::JS_OBJECT,
            instance_types::JS_ARRAY_TYPE => FastJsonStringifierResult::JS_ARRAY,
            _ => FastJsonStringifierResult::SLOW_PATH,
        }
    }

    #[inline(always)]
    pub unsafe fn resume_js_object_json_fast(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        mut comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndexRange::with_max(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::get_key(descriptors.arrow(), i);
                // Load the property using the descriptor index as the property index,
                // avoiding the need to read the property details.
                let mut property_index = descriptor_idx as i32;
                let is_inobject = property_index < in_object_properties as i32;
                let property: TaggedUnion<UnionHeapNumberBigInt, TaggedObject> = if is_inobject {
                    let offset =
                        (in_object_properties_start as i32).wrapping_add(property_index).wrapping_mul(TAGGED_SIZE);
                    <TaggedField<UnionHeapNumberBigInt>>::relaxed_load::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>>(
                        obj.base, offset,
                    )
                } else {
                    property_index = property_index.wrapping_sub(in_object_properties as i32);
                    cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
                        PropertyArray::get(
                            JSReceiver::property_array(obj.arrow() as *const JSReceiver).arrow(),
                            property_index,
                        ),
                    )
                };
                let key_name = cast::<Tagged<Name>, Tagged<String>, String, Name>(name);
                if is_undefined_object(property.base) || is_symbol(property.base) {
                    break 'next;
                }
                let mut key_result = FastJsonStringifierObjectKeyResult::Success;
                key_result = Self::serialize_object_key::<true, (), 0, (), 0>(this, key_name, comma, no_gc);
                // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
                // serialize_js_primitive_wrapper for explanation.
                let mut result = FastJsonStringifierResult::SUCCESS;
                result = Self::try_serialize_simple_object(this, property);
                match result {
                    FastJsonStringifierResult::SUCCESS => {
                        comma = true;
                    }
                    FastJsonStringifierResult::UNDEFINED => {}
                    FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_object_resume::<{ FastIterableState::JsonFast as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_any(property, result),
                        );
                        return result;
                    }
                    FastJsonStringifierResult::CHANGE_ENCODING => {
                        unreachable!();
                    }
                    FastJsonStringifierResult::SLOW_PATH | FastJsonStringifierResult::EXCEPTION => return result,
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        Self::append_character(this, b'}' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn resume_js_object_json_slow(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        mut comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndexRange::with_max(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::get_key(descriptors.arrow(), i);
                if is_symbol_heap_object(name.base) {
                    break 'next;
                }
                let details = DescriptorArray::get_details(descriptors.arrow(), i);
                if details.is_dont_enum() {
                    break 'next;
                }
                if !matches!(details.location(), PropertyLocation::Field) {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = JSReceiver::property_array(obj.arrow() as *const JSReceiver).base;
                }
                let offset = details.field_offset() as i32 * TAGGED_SIZE;
                let property = <TaggedField<UnionHeapNumberBigInt>>::relaxed_load::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                >(storage, offset);
                let key_name = cast::<Tagged<Name>, Tagged<String>, String, Name>(name);
                if is_undefined_object(property.base) || is_symbol(property.base) {
                    break 'next;
                }
                let mut key_result = FastJsonStringifierObjectKeyResult::Success;
                key_result = Self::serialize_object_key::<
                    false,
                    u32,
                    { APPEND_STRING_SWAR_STRIDE_U8 },
                    usize,
                    { APPEND_STRING_SWAR_STRIDE_U16 },
                >(this, key_name, comma, no_gc);
                if !matches!(key_result, FastJsonStringifierObjectKeyResult::Success) {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::SlowPath) {
                        return FastJsonStringifierResult::SLOW_PATH;
                    }
                }
                // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
                // serialize_js_primitive_wrapper for explanation.
                let mut result = FastJsonStringifierResult::SUCCESS;
                result = Self::try_serialize_simple_object(this, property);
                match result {
                    FastJsonStringifierResult::SUCCESS => {
                        comma = true;
                    }
                    FastJsonStringifierResult::UNDEFINED => {}
                    FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_object_resume::<{ FastIterableState::JsonSlow as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_any(property, result),
                        );
                        return result;
                    }
                    FastJsonStringifierResult::CHANGE_ENCODING => {
                        unreachable!();
                    }
                    FastJsonStringifierResult::SLOW_PATH | FastJsonStringifierResult::EXCEPTION => return result,
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        Self::append_character(this, b'}' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn resume_js_object_unknown(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        mut comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndexRange::with_max(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::get_key(descriptors.arrow(), i);
                if is_symbol_heap_object(name.base) {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    break 'next;
                }
                let details = DescriptorArray::get_details(descriptors.arrow(), i);
                if details.is_dont_enum() {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    break 'next;
                }
                if !matches!(details.location(), PropertyLocation::Field) {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = JSReceiver::property_array(obj.arrow() as *const JSReceiver).base;
                }
                let offset = details.field_offset() as i32 * TAGGED_SIZE;
                let property = <TaggedField<UnionHeapNumberBigInt>>::relaxed_load::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                >(storage, offset);
                let key_name = cast::<Tagged<Name>, Tagged<String>, String, Name>(name);
                if is_undefined_object(property.base) || is_symbol(property.base) {
                    // Even if we don't serialize the key, check if it is fast iterable to
                    // avoid false positives in DescriptorArray::fast_iterable.
                    if !is_fast_key(key_name, no_gc) {
                        DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    }
                    break 'next;
                }
                let mut key_result = FastJsonStringifierObjectKeyResult::Success;
                key_result = Self::serialize_object_key::<
                    false,
                    u32,
                    { APPEND_STRING_SWAR_STRIDE_U8 },
                    usize,
                    { APPEND_STRING_SWAR_STRIDE_U16 },
                >(this, key_name, comma, no_gc);
                if !matches!(key_result, FastJsonStringifierObjectKeyResult::Success) {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::SlowPath) {
                        return FastJsonStringifierResult::SLOW_PATH;
                    }
                }
                // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
                // serialize_js_primitive_wrapper for explanation.
                let mut result = FastJsonStringifierResult::SUCCESS;
                result = Self::try_serialize_simple_object(this, property);
                match result {
                    FastJsonStringifierResult::SUCCESS => {
                        comma = true;
                    }
                    FastJsonStringifierResult::UNDEFINED => {}
                    FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_object_resume::<{ FastIterableState::Unknown as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_any(property, result),
                        );
                        return result;
                    }
                    FastJsonStringifierResult::CHANGE_ENCODING => {
                        unreachable!();
                    }
                    FastJsonStringifierResult::SLOW_PATH | FastJsonStringifierResult::EXCEPTION => return result,
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        Self::append_character(this, b'}' as i8);
        if nof_descriptors as i32 == DescriptorArray::number_of_descriptors(descriptors.arrow()) as i32 {
            DescriptorArray::set_fast_iterable_if(
                descriptors.arrow(),
                FastIterableState::JsonFast,
                FastIterableState::Unknown,
            );
        }
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_holey_elements_no_with_interrupt_checks(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedArray::is_the_hole(elements.arrow(), (*this).isolate, i) {
            // "null" + optional comma
            if !Self::ensure_capacity(this, 5) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            Self::separator_unchecked(this, i > 0);
            Self::append_c_string_literal_unchecked::<5>(this, rt::literal(b"null\0"));
            return FastJsonStringifierResult::SUCCESS;
        }
        Self::separator(this, i > 0);
        let obj = cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
        );
        // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
        // serialize_js_primitive_wrapper for explanation.
        let mut result = FastJsonStringifierResult::SUCCESS;
        result = Self::try_serialize_simple_object(this, obj);
        match result {
            FastJsonStringifierResult::UNDEFINED => {
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                FastJsonStringifierResult::SUCCESS
            }
            FastJsonStringifierResult::CHANGE_ENCODING => unreachable!(),
            FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<{ ContinuationRecordType::ArrayResume_Holey as u32 }>(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                if matches!(result, FastJsonStringifierResult::JS_OBJECT) {
                    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                    let obj_result = Self::serialize_js_object(
                        this,
                        cast::<
                            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                            Tagged<JSObject>,
                            JSObject,
                            UnionHeapNumberBigInt,
                        >(obj),
                        &raw const no_gc,
                    );
                    if matches!(obj_result, FastJsonStringifierResult::SUCCESS) {
                        <SmallVector<ContinuationRecord, 16>>::pop_back(&raw mut (*this).stack, 1);
                    }
                    return obj_result;
                }
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_any(obj, result),
                );
                result
            }
            FastJsonStringifierResult::SUCCESS
            | FastJsonStringifierResult::SLOW_PATH
            | FastJsonStringifierResult::EXCEPTION => result,
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_holey_elements_with_interrupt_checks(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedArray::is_the_hole(elements.arrow(), (*this).isolate, i) {
            // "null" + optional comma
            if !Self::ensure_capacity(this, 5) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            Self::separator_unchecked(this, i > 0);
            Self::append_c_string_literal_unchecked::<5>(this, rt::literal(b"null\0"));
            return FastJsonStringifierResult::SUCCESS;
        }
        Self::separator(this, i > 0);
        let obj = cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
        );
        // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
        // serialize_js_primitive_wrapper for explanation.
        let mut result = FastJsonStringifierResult::SUCCESS;
        result = Self::try_serialize_simple_object(this, obj);
        match result {
            FastJsonStringifierResult::UNDEFINED => {
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                FastJsonStringifierResult::SUCCESS
            }
            FastJsonStringifierResult::CHANGE_ENCODING => unreachable!(),
            FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<
                        { ContinuationRecordType::ArrayResume_Holey_WithInterrupts as u32 },
                    >(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements), i.wrapping_add(1), length
                    ),
                );
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_any(obj, result),
                );
                result
            }
            FastJsonStringifierResult::SUCCESS
            | FastJsonStringifierResult::SLOW_PATH
            | FastJsonStringifierResult::EXCEPTION => result,
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_packed_elements_no_with_interrupt_checks(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        Self::separator(this, i > 0);
        let obj = cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
        );
        // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
        // serialize_js_primitive_wrapper for explanation.
        let mut result = FastJsonStringifierResult::SUCCESS;
        result = Self::try_serialize_simple_object(this, obj);
        match result {
            FastJsonStringifierResult::UNDEFINED => {
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                FastJsonStringifierResult::SUCCESS
            }
            FastJsonStringifierResult::CHANGE_ENCODING => unreachable!(),
            FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<{ ContinuationRecordType::ArrayResume as u32 }>(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                if matches!(result, FastJsonStringifierResult::JS_OBJECT) {
                    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                    let obj_result = Self::serialize_js_object(
                        this,
                        cast::<
                            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                            Tagged<JSObject>,
                            JSObject,
                            UnionHeapNumberBigInt,
                        >(obj),
                        &raw const no_gc,
                    );
                    if matches!(obj_result, FastJsonStringifierResult::SUCCESS) {
                        <SmallVector<ContinuationRecord, 16>>::pop_back(&raw mut (*this).stack, 1);
                    }
                    return obj_result;
                }
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_any(obj, result),
                );
                result
            }
            FastJsonStringifierResult::SUCCESS
            | FastJsonStringifierResult::SLOW_PATH
            | FastJsonStringifierResult::EXCEPTION => result,
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_packed_elements_with_interrupt_checks(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        Self::separator(this, i > 0);
        let obj = cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
        );
        // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
        // serialize_js_primitive_wrapper for explanation.
        let mut result = FastJsonStringifierResult::SUCCESS;
        result = Self::try_serialize_simple_object(this, obj);
        match result {
            FastJsonStringifierResult::UNDEFINED => {
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                FastJsonStringifierResult::SUCCESS
            }
            FastJsonStringifierResult::CHANGE_ENCODING => unreachable!(),
            FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<
                        { ContinuationRecordType::ArrayResume_WithInterrupts as u32 },
                    >(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements), i.wrapping_add(1), length
                    ),
                );
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_any(obj, result),
                );
                result
            }
            FastJsonStringifierResult::SUCCESS
            | FastJsonStringifierResult::SLOW_PATH
            | FastJsonStringifierResult::EXCEPTION => result,
        }
    }

    #[inline(never)]
    pub unsafe fn resume_from(
        this: *mut Self,
        old_stringifier: *mut FastJsonStringifier<u8>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        (*this).initial_jsobject_proto = (*old_stringifier).initial_jsobject_proto;
        (*this).initial_jsarray_proto = (*old_stringifier).initial_jsarray_proto;
        <SmallVector<ContinuationRecord, 16>>::assign(&raw mut (*this).stack, &raw const (*old_stringifier).stack);
        let mut cont = *<SmallVector<ContinuationRecord, 16>>::back(&raw mut (*this).stack);
        <SmallVector<ContinuationRecord, 16>>::pop_back(&raw mut (*this).stack, 1);
        if matches!(ContinuationRecord::type_(&raw const cont), ContinuationRecordType::ObjectKey) {
            // Serializing an object key caused an encoding change.
            let key_result = Self::serialize_object_key::<
                false,
                u32,
                { APPEND_STRING_SWAR_STRIDE_U8 },
                usize,
                { APPEND_STRING_SWAR_STRIDE_U16 },
            >(
                this,
                ContinuationRecord::object_key(&raw const cont),
                ContinuationRecord::object_key_comma(&raw const cont),
                no_gc,
            );
            if matches!(key_result, FastJsonStringifierObjectKeyResult::SlowPath) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            // Resuming due to encoding change of an object key guarantees that there
            // are at least two other objects on the stack (the value for that key, and
            // the continuation record for the object the key is a member of).
            cont = *<SmallVector<ContinuationRecord, 16>>::back(&raw mut (*this).stack);
            <SmallVector<ContinuationRecord, 16>>::pop_back(&raw mut (*this).stack, 1);
            // Check that we have the object's continuation record.
        }
        if matches!(ContinuationRecord::type_(&raw const cont), ContinuationRecordType::SimpleObject) {
            // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
            // serialize_js_primitive_wrapper for explanation.
            let result = Self::try_serialize_simple_object(this, ContinuationRecord::simple_object(&raw const cont));
            if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                return result;
            }
            // Early return if a top-level string triggered the encoding change.
            if <SmallVector<ContinuationRecord, 16>>::empty(&raw const (*this).stack) {
                return result;
            }
            cont = *<SmallVector<ContinuationRecord, 16>>::back(&raw mut (*this).stack);
            <SmallVector<ContinuationRecord, 16>>::pop_back(&raw mut (*this).stack, 1);
        }
        Self::serialize_object_continuation_record(this, cont, no_gc)
    }

    #[inline(always)]
    pub unsafe fn append_escaped_char_u16(
        this: *mut Self,
        chars: *const u16,
        length: usize,
        i: usize,
        uncopied_src_index: usize,
    ) -> usize {
        let c = *chars.add(i);
        OutBuffer::<u16>::append::<u16>(
            &raw mut (*this).buffer,
            chars.add(uncopied_src_index),
            i.wrapping_sub(uncopied_src_index),
        );
        if is_in_range_3(c, 0xD800, 0xDFFF) {
            rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
            let double_to_radix_buffer = array_vector::<i8, 2200>(double_to_radix_chars);
            if c <= 0xDBFF && i.wrapping_add(1) < length {
                let next = *chars.add(i.wrapping_add(1));
                if is_in_range_3(next, 0xDC00, 0xDFFF) {
                    // The current and next characters form a surrogate pair.
                    Self::append_character_unchecked::<u16>(this, c);
                    Self::append_character_unchecked::<u16>(this, next);
                    return 2;
                }
            }
            // Lone surrogate.
            Self::append_c_string_literal_unchecked::<3>(this, rt::literal(b"\\u\0"));
            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
            Self::append_string_unchecked(this, hex);
            return 1;
        }
        let _cmp = cmp_lt_impl_lhs::<u16>(c, 0x60);
        rt::check!(_cmp, v8_fatal, c"c < 0x60");
        Self::append_c_string_unchecked(
            this,
            (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
        );
        1
    }

    #[inline(always)]
    pub unsafe fn append_string_simd_u16(
        this: *mut Self,
        chars: *const u16,
        length: usize,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool {
        let mut needs_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut block = chars;
        let end = chars.add(length);
        let tag = rt::room!(Simd<u16, 8>);
        let mask_0x20 = set_u16(tag, 0x20);
        let mask_0x22 = set_u16(tag, 0x22);
        let mask_0x5c = set_u16(tag, 0x5c);
        let mask_0xf800 = set_u16(tag, 0xf800);
        let mask_0xd800 = set_u16(tag, 0xd800);
        while block.add(APPEND_STRING_SIMD_STRIDE_U16 - 1) < end {
            'next: {
                let input = load_u::<u16, 8>(tag, block);
                // TODO(floitsch): use operators for the comparisons when they are available
                // on RISC-V.
                let has_lt_0x20 = lt::<u16, 8>(input, mask_0x20);
                let has_0x22 = eq::<u16, 8>(input, mask_0x22);
                let has_0x5c = eq::<u16, 8>(input, mask_0x5c);
                let mut result = or_mask128::<u16, 8>(or_mask128::<u16, 8>(has_lt_0x20, has_0x22), has_0x5c);
                // Checks input >= 0xd800 && input <= 0xdfff.
                let has_surrogate = eq::<u16, 8>(and::<u16, 8>(input, mask_0xf800), mask_0xd800);
                result = or_mask128::<u16, 8>(result, has_surrogate);
                // No character that needs escaping found in block.
                if all_false::<u16, 8>(tag, result) {
                    break 'next;
                }
                needs_escaping = true;
                let index = find_known_first_true::<u16, 8>(tag, result);
                let char_index = (rt::ptr_diff(block, chars) as usize).wrapping_add(index);
                let advance = Self::append_escaped_char_u16(this, chars, length, char_index, uncopied_src_index);
                uncopied_src_index = char_index.wrapping_add(advance);
                // Advance to character after the one that was found to need escaping.
                block = block.add(index.wrapping_add(advance));
                // Subtract stride as it will be added again at the beginning of the loop.
                block = block.offset((APPEND_STRING_SIMD_STRIDE_U16 as isize).wrapping_neg());
            }
            block = block.add(APPEND_STRING_SIMD_STRIDE_U16);
        }
        // Handle remaining characters.
        let start_index = rt::ptr_diff(block, chars) as usize;
        Self::append_string_swar::<u16, usize, { APPEND_STRING_SWAR_STRIDE_U16 }>(
            this,
            chars,
            length,
            start_index,
            uncopied_src_index,
            no_gc,
        ) || needs_escaping
    }
}

pub const GLOBAL_INTERRUPT_BUDGET: u32 = 200000;

pub const ARRAY_INTERRUPT_LENGTH: u32 = 4000;

/// sizeof(string) includes \0.
pub const FAST_JSON_STRINGIFIER_SERIALIZE_SMI_BUFFER_SIZE: u32 = (size_of::<[i8; 12]>() - 1) as u32;

pub const FAST_JSON_STRINGIFIER_SERIALIZE_DOUBLE_BUFFER_SIZE: u32 = 100;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<Char> {
    pub no_gc: *const PerThreadAssertScopeEmpty<false>,
    pub this_: *mut FastJsonStringifier<Char>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure<Char> {
    pub no_gc: *const PerThreadAssertScopeEmpty<false>,
    pub this_: *mut FastJsonStringifier<Char>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<Char> {
    pub no_gc: *const PerThreadAssertScopeEmpty<false>,
    pub this_: *mut FastJsonStringifier<Char>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<Char> {
    pub no_gc: *const PerThreadAssertScopeEmpty<false>,
    pub this_: *mut FastJsonStringifier<Char>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<Char> {
    pub string: *mut Tagged<String>,
    pub _of: std::marker::PhantomData<Char>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<Char> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Char>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<Char> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Char>,
}

pub const APPEND_STRING_SWAR_STRIDE_U8: usize = size_of::<u32>() / size_of::<u8>();

pub const APPEND_STRING_SWAR_STRIDE_U16: usize = size_of::<usize>() / size_of::<u16>();

pub const APPEND_STRING_SIMD_STRIDE_U8: usize = 16;

pub const APPEND_STRING_SIMD_STRIDE_U16: usize = 8;

impl rt::Destroy for FastJsonStringifier<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastJsonStringifier<u8>) { FastJsonStringifier::<u8>::destroy(this) }
}

#[inline(always)]
pub unsafe fn can_fast_serialize_js_array_fast_path(
    object: Tagged<JSArray>,
    initial_proto: TaggedHeapObject,
    isolate: *mut Isolate,
) -> bool {
    // Check if the prototype is the initial array prototype without interesting
    // properties (toJSON).
    let map = HeapObject::map(object.arrow() as *const HeapObject);
    if Map::may_have_interesting_properties(map.arrow()) {
        return false;
    }
    let proto = Map::prototype(map.arrow()).base;
    // Note: This will also fail for sub-objects in different native contexts.
    // This should be rare and bailing-out to the slow-path is fine.
    proto.base.eq(initial_proto.base)
}

#[inline(always)]
pub unsafe fn can_fast_serialize_js_object_fast_path(
    object: Tagged<JSObject>,
    initial_proto: TaggedHeapObject,
    map: Tagged<Map>,
    isolate: *mut Isolate,
) -> bool {
    if is_custom_elements_receiver_map(map) {
        return false;
    }
    if !JSReceiver::has_fast_properties(object.arrow() as *const JSReceiver) {
        return false;
    }
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let elements = JSObject::elements(object.arrow());
    if elements.base.base.ne(roots.empty_fixed_array().base.base.base)
        && elements.base.base.ne(roots.empty_slow_element_dictionary().base.base.base)
    {
        return false;
    }
    if Map::may_have_interesting_properties(map.arrow()) {
        return false;
    }
    let proto = Map::prototype(map.arrow()).base;
    // Note: This will also fail for sub-objects in different native contexts.
    // This should be rare and bailing-out to the slow-path is fine.
    proto.base.eq(initial_proto.base)
}

impl<Char: Copy> Construct<Isolate> for FastJsonStringifier<Char> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        FastJsonStringifier::<Char>::construct(this, isolate)
    }
}

impl FastJsonStringifier<u8> {
    pub unsafe fn serialize_object_key_no_no_escaping(
        this: *mut Self,
        key: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        // This is slightly faster than the switch over instance types.
        let roots = ReadOnlyRoots::from_isolate((*this).isolate);
        let map = HeapObject::map(key.arrow() as *const HeapObject);
        if map.base.base.eq(roots.internalized_one_byte_string_map().base.base.base) {
            Self::serialize_object_key_no_escaping_no_no_escaping::<
                SeqOneByteString,
                u8,
                u32,
                { APPEND_STRING_SWAR_STRIDE_U8 },
            >(this, key, comma, no_gc)
        } else if map.base.base.eq(roots.external_internalized_one_byte_string_map().base.base.base)
            || map.base.base.eq(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
        {
            Self::serialize_object_key_no_escaping_2::<ExternalOneByteString, u8, u32, { APPEND_STRING_SWAR_STRIDE_U8 }>(
                this, key, comma, no_gc,
            )
        } else {
            // no_escaping implies that all keys are one-byte.
            FastJsonStringifierObjectKeyResult::ChangeEncoding
        }
    }

    pub unsafe fn serialize_object_key_no_escaping(
        this: *mut Self,
        key: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        // This is slightly faster than the switch over instance types.
        let roots = ReadOnlyRoots::from_isolate((*this).isolate);
        let map = HeapObject::map(key.arrow() as *const HeapObject);
        if map.base.base.eq(roots.internalized_one_byte_string_map().base.base.base) {
            Self::serialize_object_key_no_escaping_no_escaping_2::<SeqOneByteString, u8>(this, key, comma, no_gc)
        } else if map.base.base.eq(roots.external_internalized_one_byte_string_map().base.base.base)
            || map.base.base.eq(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
        {
            Self::serialize_object_key_no_escaping_no_escaping::<ExternalOneByteString, u8>(this, key, comma, no_gc)
        } else {
            // no_escaping implies that all keys are one-byte.
            unreachable!()
        }
    }

    pub unsafe fn try_serialize_simple_object(
        this: *mut Self,
        object: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
    ) -> FastJsonStringifierResult {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        // GCMole doesn't handle NoGC interrupts correctly.
        if is_smi_object(object.base) {
            Self::serialize_smi(
                this,
                cast::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, TaggedSmi, Smi, UnionHeapNumberBigInt>(object),
            );
            return FastJsonStringifierResult::SUCCESS;
        }
        let obj = cast::<
            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
            TaggedHeapObject,
            HeapObject,
            UnionHeapNumberBigInt,
        >(object);
        let map = HeapObject::map(obj.arrow());
        let instance_type = Map::instance_type(map.arrow());
        match instance_type {
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::SEQ_ONE_BYTE_STRING_TYPE => {
                Self::serialize_string_3::<SeqOneByteString, u8, u32, { APPEND_STRING_SWAR_STRIDE_U8 }>(
                    this,
                    obj,
                    &raw const no_gc,
                )
            }
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => Self::serialize_string::<
                ExternalOneByteString,
                u8,
                u32,
                { APPEND_STRING_SWAR_STRIDE_U8 },
            >(this, obj, &raw const no_gc),
            instance_types::THIN_ONE_BYTE_STRING_TYPE => {
                let actual = <Tagged<String>>::from_tagged::<InternalizedString>(ThinString::actual(
                    cast::<TaggedHeapObject, Tagged<ThinString>, ThinString, HeapObject>(obj).arrow(),
                ));
                if is_external_string_heap_object(actual.base) {
                    Self::serialize_string::<ExternalOneByteString, u8, u32, { APPEND_STRING_SWAR_STRIDE_U8 }>(
                        this,
                        actual.base,
                        &raw const no_gc,
                    )
                } else {
                    Self::serialize_string_3::<SeqOneByteString, u8, u32, { APPEND_STRING_SWAR_STRIDE_U8 }>(
                        this,
                        actual.base,
                        &raw const no_gc,
                    )
                }
            }
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE | instance_types::SEQ_TWO_BYTE_STRING_TYPE => {
                Self::serialize_string_2(this, obj, no_gc)
            }
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => Self::serialize_string_2(this, obj, no_gc),
            instance_types::THIN_TWO_BYTE_STRING_TYPE => FastJsonStringifierResult::CHANGE_ENCODING,
            instance_types::HEAP_NUMBER_TYPE => {
                Self::serialize_double(
                    this,
                    HeapNumber::value(
                        cast::<TaggedHeapObject, Tagged<HeapNumber>, HeapNumber, HeapObject>(obj).arrow(),
                    ),
                );
                FastJsonStringifierResult::SUCCESS
            }
            instance_types::ODDBALL_TYPE => {
                match Oddball::kind(cast::<TaggedHeapObject, Tagged<Oddball>, Oddball, HeapObject>(obj).arrow()) {
                    Oddball::FALSE => {
                        Self::append_c_string_literal::<6>(this, rt::literal(b"false\0"));
                        FastJsonStringifierResult::SUCCESS
                    }
                    Oddball::TRUE => {
                        Self::append_c_string_literal::<5>(this, rt::literal(b"true\0"));
                        FastJsonStringifierResult::SUCCESS
                    }
                    Oddball::NULL => {
                        Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                        FastJsonStringifierResult::SUCCESS
                    }
                    _ => FastJsonStringifierResult::UNDEFINED,
                }
            }
            instance_types::SYMBOL_TYPE => FastJsonStringifierResult::UNDEFINED,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => Self::serialize_js_primitive_wrapper(
                this,
                cast::<TaggedHeapObject, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, HeapObject>(obj),
                &raw const no_gc,
            ),
            instance_types::JS_OBJECT_TYPE => FastJsonStringifierResult::JS_OBJECT,
            instance_types::JS_ARRAY_TYPE => FastJsonStringifierResult::JS_ARRAY,
            _ => FastJsonStringifierResult::SLOW_PATH,
        }
    }

    #[inline(always)]
    pub unsafe fn resume_js_object_json_fast(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        mut comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndexRange::with_max(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::get_key(descriptors.arrow(), i);
                // Load the property using the descriptor index as the property index,
                // avoiding the need to read the property details.
                let mut property_index = descriptor_idx as i32;
                let is_inobject = property_index < in_object_properties as i32;
                let property: TaggedUnion<UnionHeapNumberBigInt, TaggedObject> = if is_inobject {
                    let offset =
                        (in_object_properties_start as i32).wrapping_add(property_index).wrapping_mul(TAGGED_SIZE);
                    <TaggedField<UnionHeapNumberBigInt>>::relaxed_load::<TaggedUnion<UnionHeapNumberBigInt, TaggedObject>>(
                        obj.base, offset,
                    )
                } else {
                    property_index = property_index.wrapping_sub(in_object_properties as i32);
                    cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
                        PropertyArray::get(
                            JSReceiver::property_array(obj.arrow() as *const JSReceiver).arrow(),
                            property_index,
                        ),
                    )
                };
                let key_name = cast::<Tagged<Name>, Tagged<String>, String, Name>(name);
                if is_undefined_object(property.base) || is_symbol(property.base) {
                    break 'next;
                }
                let mut key_result = FastJsonStringifierObjectKeyResult::Success;
                key_result = Self::serialize_object_key_no_escaping(this, key_name, comma, no_gc);
                // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
                // serialize_js_primitive_wrapper for explanation.
                let mut result = FastJsonStringifierResult::SUCCESS;
                result = Self::try_serialize_simple_object(this, property);
                match result {
                    FastJsonStringifierResult::SUCCESS => {
                        comma = true;
                    }
                    FastJsonStringifierResult::UNDEFINED => {}
                    FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_object_resume::<{ FastIterableState::JsonFast as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_any(property, result),
                        );
                        return result;
                    }
                    FastJsonStringifierResult::CHANGE_ENCODING => {
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_object_resume::<{ FastIterableState::JsonFast as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_simple_object(property),
                        );
                        return result;
                    }
                    FastJsonStringifierResult::SLOW_PATH | FastJsonStringifierResult::EXCEPTION => return result,
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        Self::append_character(this, b'}' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn resume_js_object_json_slow(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        mut comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndexRange::with_max(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::get_key(descriptors.arrow(), i);
                if is_symbol_heap_object(name.base) {
                    break 'next;
                }
                let details = DescriptorArray::get_details(descriptors.arrow(), i);
                if details.is_dont_enum() {
                    break 'next;
                }
                if !matches!(details.location(), PropertyLocation::Field) {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = JSReceiver::property_array(obj.arrow() as *const JSReceiver).base;
                }
                let offset = details.field_offset() as i32 * TAGGED_SIZE;
                let property = <TaggedField<UnionHeapNumberBigInt>>::relaxed_load::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                >(storage, offset);
                let key_name = cast::<Tagged<Name>, Tagged<String>, String, Name>(name);
                if is_undefined_object(property.base) || is_symbol(property.base) {
                    break 'next;
                }
                let mut key_result = FastJsonStringifierObjectKeyResult::Success;
                key_result = Self::serialize_object_key_no_no_escaping(this, key_name, comma, no_gc);
                if !matches!(key_result, FastJsonStringifierObjectKeyResult::Success) {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::SlowPath) {
                        return FastJsonStringifierResult::SLOW_PATH;
                    }
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::ChangeEncoding) {
                        <SmallVector<ContinuationRecord, 16>>::emplace_back(
                            &raw mut (*this).stack,
                            &mut ContinuationRecord::for_js_object_resume::<{ FastIterableState::JsonSlow as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        if is_js_object_exact(property.base) {
                            <SmallVector<ContinuationRecord, 16>>::emplace_back(
                                &raw mut (*this).stack,
                                &mut ContinuationRecord::for_js_object(property),
                            );
                        } else if is_js_array(property.base) {
                            <SmallVector<ContinuationRecord, 16>>::emplace_back(
                                &raw mut (*this).stack,
                                &mut ContinuationRecord::for_js_array(property),
                            );
                        } else {
                            <SmallVector<ContinuationRecord, 16>>::emplace_back(
                                &raw mut (*this).stack,
                                &mut ContinuationRecord::for_simple_object(property),
                            );
                        }
                        <SmallVector<ContinuationRecord, 16>>::emplace_back(
                            &raw mut (*this).stack,
                            &mut ContinuationRecord::for_object_key(key_name, comma),
                        );
                        return FastJsonStringifierResult::CHANGE_ENCODING;
                    }
                }
                // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
                // serialize_js_primitive_wrapper for explanation.
                let mut result = FastJsonStringifierResult::SUCCESS;
                result = Self::try_serialize_simple_object(this, property);
                match result {
                    FastJsonStringifierResult::SUCCESS => {
                        comma = true;
                    }
                    FastJsonStringifierResult::UNDEFINED => {}
                    FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_object_resume::<{ FastIterableState::JsonSlow as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_any(property, result),
                        );
                        return result;
                    }
                    FastJsonStringifierResult::CHANGE_ENCODING => {
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_object_resume::<{ FastIterableState::JsonSlow as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_simple_object(property),
                        );
                        return result;
                    }
                    FastJsonStringifierResult::SLOW_PATH | FastJsonStringifierResult::EXCEPTION => return result,
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        Self::append_character(this, b'}' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn resume_js_object_unknown(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        mut comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        let mut range = InternalIndexRange::with_max(start_descriptor_idx as usize, nof_descriptors as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                let descriptor_idx = i.as_uint32() as u16;
                let name = DescriptorArray::get_key(descriptors.arrow(), i);
                if is_symbol_heap_object(name.base) {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    break 'next;
                }
                let details = DescriptorArray::get_details(descriptors.arrow(), i);
                if details.is_dont_enum() {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    break 'next;
                }
                if !matches!(details.location(), PropertyLocation::Field) {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = JSReceiver::property_array(obj.arrow() as *const JSReceiver).base;
                }
                let offset = details.field_offset() as i32 * TAGGED_SIZE;
                let property = <TaggedField<UnionHeapNumberBigInt>>::relaxed_load::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                >(storage, offset);
                let key_name = cast::<Tagged<Name>, Tagged<String>, String, Name>(name);
                if is_undefined_object(property.base) || is_symbol(property.base) {
                    // Even if we don't serialize the key, check if it is fast iterable to
                    // avoid false positives in DescriptorArray::fast_iterable.
                    if !is_fast_key(key_name, no_gc) {
                        DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    }
                    break 'next;
                }
                let mut key_result = FastJsonStringifierObjectKeyResult::Success;
                key_result = Self::serialize_object_key_no_no_escaping(this, key_name, comma, no_gc);
                if !matches!(key_result, FastJsonStringifierObjectKeyResult::Success) {
                    DescriptorArray::set_fast_iterable(descriptors.arrow(), FastIterableState::JsonSlow);
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::SlowPath) {
                        return FastJsonStringifierResult::SLOW_PATH;
                    }
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::ChangeEncoding) {
                        <SmallVector<ContinuationRecord, 16>>::emplace_back(
                            &raw mut (*this).stack,
                            &mut ContinuationRecord::for_js_object_resume::<{ FastIterableState::Unknown as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        if is_js_object_exact(property.base) {
                            <SmallVector<ContinuationRecord, 16>>::emplace_back(
                                &raw mut (*this).stack,
                                &mut ContinuationRecord::for_js_object(property),
                            );
                        } else if is_js_array(property.base) {
                            <SmallVector<ContinuationRecord, 16>>::emplace_back(
                                &raw mut (*this).stack,
                                &mut ContinuationRecord::for_js_array(property),
                            );
                        } else {
                            <SmallVector<ContinuationRecord, 16>>::emplace_back(
                                &raw mut (*this).stack,
                                &mut ContinuationRecord::for_simple_object(property),
                            );
                        }
                        <SmallVector<ContinuationRecord, 16>>::emplace_back(
                            &raw mut (*this).stack,
                            &mut ContinuationRecord::for_object_key(key_name, comma),
                        );
                        return FastJsonStringifierResult::CHANGE_ENCODING;
                    }
                }
                // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
                // serialize_js_primitive_wrapper for explanation.
                let mut result = FastJsonStringifierResult::SUCCESS;
                result = Self::try_serialize_simple_object(this, property);
                match result {
                    FastJsonStringifierResult::SUCCESS => {
                        comma = true;
                    }
                    FastJsonStringifierResult::UNDEFINED => {}
                    FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_object_resume::<{ FastIterableState::Unknown as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_any(property, result),
                        );
                        return result;
                    }
                    FastJsonStringifierResult::CHANGE_ENCODING => {
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_js_object_resume::<{ FastIterableState::Unknown as u8 }>(
                                TaggedUnion::<UnionHeapNumberBigInt, TaggedObject>::from_tagged::<JSObject>(obj),
                                descriptor_idx.wrapping_add(1),
                                nof_descriptors,
                                in_object_properties,
                                in_object_properties_start,
                                descriptors,
                            ),
                        );
                        <SmallVector<ContinuationRecord, 16>>::push_back(
                            &raw mut (*this).stack,
                            ContinuationRecord::for_simple_object(property),
                        );
                        return result;
                    }
                    FastJsonStringifierResult::SLOW_PATH | FastJsonStringifierResult::EXCEPTION => return result,
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        Self::append_character(this, b'}' as i8);
        if nof_descriptors as i32 == DescriptorArray::number_of_descriptors(descriptors.arrow()) as i32 {
            DescriptorArray::set_fast_iterable_if(
                descriptors.arrow(),
                FastIterableState::JsonFast,
                FastIterableState::Unknown,
            );
        }
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_holey_elements_no_with_interrupt_checks(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedArray::is_the_hole(elements.arrow(), (*this).isolate, i) {
            // "null" + optional comma
            if !Self::ensure_capacity(this, 5) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            Self::separator_unchecked(this, i > 0);
            Self::append_c_string_literal_unchecked::<5>(this, rt::literal(b"null\0"));
            return FastJsonStringifierResult::SUCCESS;
        }
        Self::separator(this, i > 0);
        let obj = cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
        );
        // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
        // serialize_js_primitive_wrapper for explanation.
        let mut result = FastJsonStringifierResult::SUCCESS;
        result = Self::try_serialize_simple_object(this, obj);
        match result {
            FastJsonStringifierResult::UNDEFINED => {
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                FastJsonStringifierResult::SUCCESS
            }
            FastJsonStringifierResult::CHANGE_ENCODING => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<{ ContinuationRecordType::ArrayResume_Holey as u32 }>(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_simple_object(obj),
                );
                result
            }
            FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<{ ContinuationRecordType::ArrayResume_Holey as u32 }>(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                if matches!(result, FastJsonStringifierResult::JS_OBJECT) {
                    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                    let obj_result = Self::serialize_js_object(
                        this,
                        cast::<
                            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                            Tagged<JSObject>,
                            JSObject,
                            UnionHeapNumberBigInt,
                        >(obj),
                        &raw const no_gc,
                    );
                    if matches!(obj_result, FastJsonStringifierResult::SUCCESS) {
                        <SmallVector<ContinuationRecord, 16>>::pop_back(&raw mut (*this).stack, 1);
                    }
                    return obj_result;
                }
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_any(obj, result),
                );
                result
            }
            FastJsonStringifierResult::SUCCESS
            | FastJsonStringifierResult::SLOW_PATH
            | FastJsonStringifierResult::EXCEPTION => result,
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_holey_elements_with_interrupt_checks(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        if FixedArray::is_the_hole(elements.arrow(), (*this).isolate, i) {
            // "null" + optional comma
            if !Self::ensure_capacity(this, 5) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            Self::separator_unchecked(this, i > 0);
            Self::append_c_string_literal_unchecked::<5>(this, rt::literal(b"null\0"));
            return FastJsonStringifierResult::SUCCESS;
        }
        Self::separator(this, i > 0);
        let obj = cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
        );
        // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
        // serialize_js_primitive_wrapper for explanation.
        let mut result = FastJsonStringifierResult::SUCCESS;
        result = Self::try_serialize_simple_object(this, obj);
        match result {
            FastJsonStringifierResult::UNDEFINED => {
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                FastJsonStringifierResult::SUCCESS
            }
            FastJsonStringifierResult::CHANGE_ENCODING => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<
                        { ContinuationRecordType::ArrayResume_Holey_WithInterrupts as u32 },
                    >(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements), i.wrapping_add(1), length
                    ),
                );
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_simple_object(obj),
                );
                result
            }
            FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<
                        { ContinuationRecordType::ArrayResume_Holey_WithInterrupts as u32 },
                    >(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements), i.wrapping_add(1), length
                    ),
                );
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_any(obj, result),
                );
                result
            }
            FastJsonStringifierResult::SUCCESS
            | FastJsonStringifierResult::SLOW_PATH
            | FastJsonStringifierResult::EXCEPTION => result,
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_packed_elements_no_with_interrupt_checks(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        Self::separator(this, i > 0);
        let obj = cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
        );
        // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
        // serialize_js_primitive_wrapper for explanation.
        let mut result = FastJsonStringifierResult::SUCCESS;
        result = Self::try_serialize_simple_object(this, obj);
        match result {
            FastJsonStringifierResult::UNDEFINED => {
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                FastJsonStringifierResult::SUCCESS
            }
            FastJsonStringifierResult::CHANGE_ENCODING => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<{ ContinuationRecordType::ArrayResume as u32 }>(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_simple_object(obj),
                );
                result
            }
            FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<{ ContinuationRecordType::ArrayResume as u32 }>(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements),
                        i.wrapping_add(1),
                        length,
                    ),
                );
                if matches!(result, FastJsonStringifierResult::JS_OBJECT) {
                    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
                    let obj_result = Self::serialize_js_object(
                        this,
                        cast::<
                            TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                            Tagged<JSObject>,
                            JSObject,
                            UnionHeapNumberBigInt,
                        >(obj),
                        &raw const no_gc,
                    );
                    if matches!(obj_result, FastJsonStringifierResult::SUCCESS) {
                        <SmallVector<ContinuationRecord, 16>>::pop_back(&raw mut (*this).stack, 1);
                    }
                    return obj_result;
                }
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_any(obj, result),
                );
                result
            }
            FastJsonStringifierResult::SUCCESS
            | FastJsonStringifierResult::SLOW_PATH
            | FastJsonStringifierResult::EXCEPTION => result,
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_packed_elements_with_interrupt_checks(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        Self::separator(this, i > 0);
        let obj = cast::<TaggedObject, TaggedUnion<UnionHeapNumberBigInt, TaggedObject>, UnionHeapNumberBigInt, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                elements.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
        );
        // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
        // serialize_js_primitive_wrapper for explanation.
        let mut result = FastJsonStringifierResult::SUCCESS;
        result = Self::try_serialize_simple_object(this, obj);
        match result {
            FastJsonStringifierResult::UNDEFINED => {
                Self::append_c_string_literal::<5>(this, rt::literal(b"null\0"));
                FastJsonStringifierResult::SUCCESS
            }
            FastJsonStringifierResult::CHANGE_ENCODING => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<
                        { ContinuationRecordType::ArrayResume_WithInterrupts as u32 },
                    >(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements), i.wrapping_add(1), length
                    ),
                );
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_simple_object(obj),
                );
                result
            }
            FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_array_resume::<
                        { ContinuationRecordType::ArrayResume_WithInterrupts as u32 },
                    >(
                        <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(elements), i.wrapping_add(1), length
                    ),
                );
                <SmallVector<ContinuationRecord, 16>>::push_back(
                    &raw mut (*this).stack,
                    ContinuationRecord::for_js_any(obj, result),
                );
                result
            }
            FastJsonStringifierResult::SUCCESS
            | FastJsonStringifierResult::SLOW_PATH
            | FastJsonStringifierResult::EXCEPTION => result,
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_object(
        this: *mut Self,
        object: TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        // Initial checks if using the fast-path is possible in general.
        if !object.base.base.is_smi() && (is_js_object(object.base) || is_js_array(object.base)) {
            let obj = cast::<
                TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                TaggedHeapObject,
                HeapObject,
                UnionHeapNumberBigInt,
            >(object);
            // Load initial JSObject/JSArray prototypes from native context.
            let meta_map = HeapObject::map(HeapObject::map(obj.arrow()).arrow() as *const HeapObject);
            // Don't deal with context-less meta maps.
            if meta_map.base.base.eq(ReadOnlyRoots::from_isolate((*this).isolate).meta_map().base.base.base) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            let native_context = Map::native_context(meta_map.arrow());
            (*this).initial_jsobject_proto =
                Context::initial_object_prototype(native_context.arrow() as *const Context).base;
            (*this).initial_jsarray_proto =
                Context::initial_array_prototype(native_context.arrow() as *const Context).base;
            // Prototypes don't have interesting properties (toJSON).
            if Map::may_have_interesting_properties(HeapObject::map((*this).initial_jsarray_proto.arrow()).arrow()) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            if Map::may_have_interesting_properties(HeapObject::map((*this).initial_jsobject_proto.arrow()).arrow()) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            // JSArray's prototype is the initial object prototype.
            let jsarray_proto_proto =
                Map::prototype(HeapObject::map((*this).initial_jsarray_proto.arrow()).arrow()).base;
            if jsarray_proto_proto.base.ne((*this).initial_jsobject_proto.base) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
        }
        // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
        // serialize_js_primitive_wrapper for explanation.
        // Serialize object.
        let result = Self::try_serialize_simple_object(this, object);
        if matches!(result, FastJsonStringifierResult::CHANGE_ENCODING) {
            <SmallVector<ContinuationRecord, 16>>::push_back(
                &raw mut (*this).stack,
                ContinuationRecord::for_simple_object(object),
            );
            return result;
        }
        if !matches!(result, FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY) {
            return result;
        }
        Self::serialize_object_continuation_record(this, ContinuationRecord::for_js_any(object, result), no_gc)
    }
}

impl FastJsonStringifier<u16> {
    pub unsafe fn serialize_object_key<const NO_ESCAPING: bool, T: Copy, const N: usize, U: Copy, const M: usize>(
        this: *mut Self,
        key: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult
    where
        Self: SerializeObjectKey_2<SeqOneByteString, NO_ESCAPING, u8, T, N>
            + SerializeObjectKey<ExternalOneByteString, NO_ESCAPING, u8, T, N>
            + SerializeObjectKey_2<SeqTwoByteString, NO_ESCAPING, u16, U, M>
            + SerializeObjectKey<ExternalTwoByteString, NO_ESCAPING, u16, U, M>,
    {
        // This is slightly faster than the switch over instance types.
        let roots = ReadOnlyRoots::from_isolate((*this).isolate);
        let map = HeapObject::map(key.arrow() as *const HeapObject);
        if map.base.base.eq(roots.internalized_one_byte_string_map().base.base.base) {
            return <Self as SerializeObjectKey_2<SeqOneByteString, NO_ESCAPING, u8, T, N>>::serialize_object_key(
                this, key, comma, no_gc,
            );
        } else if map.base.base.eq(roots.external_internalized_one_byte_string_map().base.base.base)
            || map.base.base.eq(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
        {
            return <Self as SerializeObjectKey<ExternalOneByteString, NO_ESCAPING, u8, T, N>>::serialize_object_key(
                this, key, comma, no_gc,
            );
        } else if map.base.base.eq(roots.internalized_two_byte_string_map().base.base.base) {
            return <Self as SerializeObjectKey_2<SeqTwoByteString, NO_ESCAPING, u16, U, M>>::serialize_object_key(
                this, key, comma, no_gc,
            );
        } else if map.base.base.eq(roots.external_internalized_two_byte_string_map().base.base.base)
            || map.base.base.eq(roots.uncached_external_internalized_two_byte_string_map().base.base.base)
        {
            return <Self as SerializeObjectKey<ExternalTwoByteString, NO_ESCAPING, u16, U, M>>::serialize_object_key(
                this, key, comma, no_gc,
            );
        }
        unreachable!()
    }
}

/// The worst case length of an escaped character is 6. Shifting the string
/// length left by 3 is a more pessimistic estimate, but faster to calculate.
pub unsafe fn max_escaped_string_length(length: usize) -> usize { length << 3 }

pub trait SerializeObjectKey<StringT, const NO_ESCAPING: bool, T, U, const N: usize>: Sized {
    unsafe fn serialize_object_key(
        this: *mut Self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult;
}

pub trait SerializeObjectKey_2<StringT, const NO_ESCAPING: bool, T, U, const N: usize>: Sized {
    unsafe fn serialize_object_key(
        this: *mut Self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult;
}

impl<StringT: Copy, Char: Copy, T: Copy, U: Copy, const N: usize> SerializeObjectKey<StringT, false, T, U, N>
    for FastJsonStringifier<Char>
where
    StringT: GetChars_2<T>,
    OutBuffer<Char>: Extend + AppendCharacter<i8>,
    Self: AppendStringSimd<T> + AppendEscapedChar<T>,
    U: NeedsEscape<T>,
    T: DoNotEscape,
    *mut Char: CopyChars<T>,
{
    #[inline(always)]
    unsafe fn serialize_object_key(
        this: *mut Self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        FastJsonStringifier::<Char>::serialize_object_key_no_escaping_2::<StringT, T, U, N>(this, obj, comma, no_gc)
    }
}

impl<StringT: Copy, Char: Copy, T: Copy> SerializeObjectKey<StringT, true, T, (), 0> for FastJsonStringifier<Char>
where
    StringT: GetChars_2<T>,
    OutBuffer<Char>: Extend + AppendCharacter<i8>,
    *mut Char: CopyChars<T>,
{
    #[inline(always)]
    unsafe fn serialize_object_key(
        this: *mut Self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        FastJsonStringifier::<Char>::serialize_object_key_no_escaping_no_escaping::<StringT, T>(this, obj, comma, no_gc)
    }
}

impl<StringT: Copy, Char: Copy, T: Copy, U: Copy, const N: usize> SerializeObjectKey_2<StringT, false, T, U, N>
    for FastJsonStringifier<Char>
where
    StringT: GetChars<T>,
    OutBuffer<Char>: Extend + AppendCharacter<i8>,
    Self: AppendStringSimd<T> + AppendEscapedChar<T>,
    U: NeedsEscape<T>,
    T: DoNotEscape,
    *mut Char: CopyChars<T>,
{
    #[inline(always)]
    unsafe fn serialize_object_key(
        this: *mut Self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        FastJsonStringifier::<Char>::serialize_object_key_no_escaping_no_no_escaping::<StringT, T, U, N>(
            this, obj, comma, no_gc,
        )
    }
}

impl<StringT: Copy, Char: Copy, T: Copy> SerializeObjectKey_2<StringT, true, T, (), 0> for FastJsonStringifier<Char>
where
    StringT: GetChars<T>,
    OutBuffer<Char>: Extend + AppendCharacter<i8>,
    *mut Char: CopyChars<T>,
{
    #[inline(always)]
    unsafe fn serialize_object_key(
        this: *mut Self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierObjectKeyResult {
        FastJsonStringifier::<Char>::serialize_object_key_no_escaping_no_escaping_2::<StringT, T>(
            this, obj, comma, no_gc,
        )
    }
}

impl FastJsonStringifier<u8> {
    #[inline(always)]
    pub unsafe fn serialize_string_2(
        this: *mut Self,
        obj: TaggedHeapObject,
        no_gc: PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifierResult::CHANGE_ENCODING
    }
}

pub unsafe fn get_builtin(isolate: *mut Isolate, obj: Tagged<JSObject>, name: DirectHandle<Name>) -> Builtin {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_handle = direct_handle_tagged::<Tagged<JSObject>, JSObject>(obj, isolate);
    rt::local!(
        it = LookupIterator::construct_with_lookup_start_object(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(obj_handle),
            name,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(obj_handle),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    if !LookupIterator::is_found(it) {
        return builtin::NoBuiltinId;
    }
    if !matches!(LookupIterator::state(it), LookupIteratorState::DATA) {
        return builtin::NoBuiltinId;
    }
    let fun = DirectHandle::<Object>::from_handle(LookupIterator::get_data_value(
        it,
        StrongAlias::<AllowAllocationTag, bool>::from_move(false),
    ));
    if !is_js_function(fun.deref_object()) {
        return builtin::NoBuiltinId;
    }
    Code::builtin_id(
        JSFunction::code(
            cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(fun.deref_object()).arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        )
        .arrow(),
    )
}

impl<Char: Copy> FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<SeqOneByteString>) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        *mut Char: CopyChars<u8>,
    {
        FastJsonStringifier::<Char>::serialize_string_3::<SeqOneByteString, u8, u32, { APPEND_STRING_SWAR_STRIDE_U8 }>(
            (*this).this_,
            str_.base,
            (*this).no_gc,
        )
    }
}

impl FastJsonStringifierSerializeJSPrimitiveWrapperClosure<u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::serialize_string_2((*this).this_, str_.base, *(*this).no_gc)
    }
}

impl FastJsonStringifierSerializeJSPrimitiveWrapperClosure<u16> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::serialize_string_3::<SeqTwoByteString, u16, usize, { APPEND_STRING_SWAR_STRIDE_U16 }>(
            (*this).this_,
            str_.base,
            (*this).no_gc,
        )
    }
}

impl<Char: Copy> FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<ExternalOneByteString>) -> FastJsonStringifierResult
    where
        OutBuffer<Char>: Extend + AppendCharacter<i8>,
        *mut Char: CopyChars<u8>,
    {
        FastJsonStringifier::<Char>::serialize_string::<ExternalOneByteString, u8, u32, { APPEND_STRING_SWAR_STRIDE_U8 }>(
            (*this).this_,
            str_.base,
            (*this).no_gc,
        )
    }
}

impl FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::serialize_string_2((*this).this_, str_.base, *(*this).no_gc)
    }
}

impl FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<u16> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::serialize_string::<
            ExternalTwoByteString,
            u16,
            usize,
            { APPEND_STRING_SWAR_STRIDE_U16 },
        >((*this).this_, str_.base, (*this).no_gc)
    }
}

impl<Char: Copy> FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<ThinString>) -> FastJsonStringifierResult {
        <Tagged<String>>::assign::<Tagged<InternalizedString>, InternalizedString>(
            (*this).string,
            ThinString::actual(str_.arrow()),
        );
        // UNDEFINED is misused here to indicate that we continue after
        // unwrapping.
        FastJsonStringifierResult::UNDEFINED
    }
}

impl<Char: Copy> FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<ConsString>) -> FastJsonStringifierResult {
        FastJsonStringifierResult::SLOW_PATH
    }
}

impl<Char: Copy> FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<SlicedString>) -> FastJsonStringifierResult {
        FastJsonStringifierResult::SLOW_PATH
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult;
}

impl Call for FastJsonStringifierSerializeJSPrimitiveWrapperClosure<u8> {
    #[inline(always)]
    unsafe fn call(this: *const Self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult {
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure::<u8>::call(this, str_)
    }
}

impl Call for FastJsonStringifierSerializeJSPrimitiveWrapperClosure<u16> {
    #[inline(always)]
    unsafe fn call(this: *const Self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult {
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure::<u16>::call(this, str_)
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult;
}

impl Call_2 for FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<u8> {
    #[inline(always)]
    unsafe fn call(this: *const Self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult {
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2::<u8>::call(this, str_)
    }
}

impl Call_2 for FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<u16> {
    #[inline(always)]
    unsafe fn call(this: *const Self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult {
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2::<u16>::call(this, str_)
    }
}

pub trait ResumeJsObject: Sized {
    unsafe fn resume_js_object(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult;
}

pub trait ResumeJsObject_2: Sized {
    unsafe fn resume_js_object(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult;
}

pub trait ResumeJsObject_3: Sized {
    unsafe fn resume_js_object(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult;
}

impl ResumeJsObject for FastJsonStringifier<u8> {
    #[inline(always)]
    unsafe fn resume_js_object(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::resume_js_object_json_fast(
            this,
            obj,
            start_descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
            comma,
            no_gc,
        )
    }
}

impl ResumeJsObject_2 for FastJsonStringifier<u8> {
    #[inline(always)]
    unsafe fn resume_js_object(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::resume_js_object_json_slow(
            this,
            obj,
            start_descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
            comma,
            no_gc,
        )
    }
}

impl ResumeJsObject_3 for FastJsonStringifier<u8> {
    #[inline(always)]
    unsafe fn resume_js_object(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::resume_js_object_unknown(
            this,
            obj,
            start_descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
            comma,
            no_gc,
        )
    }
}

impl ResumeJsObject for FastJsonStringifier<u16> {
    #[inline(always)]
    unsafe fn resume_js_object(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::resume_js_object_json_fast(
            this,
            obj,
            start_descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
            comma,
            no_gc,
        )
    }
}

impl ResumeJsObject_2 for FastJsonStringifier<u16> {
    #[inline(always)]
    unsafe fn resume_js_object(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::resume_js_object_json_slow(
            this,
            obj,
            start_descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
            comma,
            no_gc,
        )
    }
}

impl ResumeJsObject_3 for FastJsonStringifier<u16> {
    #[inline(always)]
    unsafe fn resume_js_object(
        this: *mut Self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        comma: bool,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::resume_js_object_unknown(
            this,
            obj,
            start_descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
            comma,
            no_gc,
        )
    }
}

pub trait SerializeFixedArrayElement<T, const KIND: u8, const WITH_INTERRUPT_CHECKS: bool>: Sized {
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<T>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult;
}

impl<const N: bool, Char: Copy>
    SerializeFixedArrayElement<FixedDoubleArray, { ElementsKind::HOLEY_DOUBLE_ELEMENTS as u8 }, N>
    for FastJsonStringifier<Char>
where
    OutBuffer<Char>: Extend + AppendCharacter<i8>,
    *mut Char: CopyChars<u8>,
{
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedDoubleArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<Char>::serialize_fixed_array_element(this, elements, i, length)
    }
}

impl SerializeFixedArrayElement<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }, false> for FastJsonStringifier<u8> {
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::serialize_fixed_array_element_holey_elements_no_with_interrupt_checks(
            this, elements, i, length,
        )
    }
}

impl SerializeFixedArrayElement<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }, true> for FastJsonStringifier<u8> {
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::serialize_fixed_array_element_holey_elements_with_interrupt_checks(
            this, elements, i, length,
        )
    }
}

impl<const N: bool, Char: Copy> SerializeFixedArrayElement<FixedArray, { ElementsKind::HOLEY_SMI_ELEMENTS as u8 }, N>
    for FastJsonStringifier<Char>
where
    OutBuffer<Char>: Extend + AppendCharacter<i8>,
    *mut Char: CopyChars<u8>,
{
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<Char>::serialize_fixed_array_element_holey_smi_elements(this, elements, i, length)
    }
}

impl<const N: bool, Char: Copy>
    SerializeFixedArrayElement<FixedDoubleArray, { ElementsKind::PACKED_DOUBLE_ELEMENTS as u8 }, N>
    for FastJsonStringifier<Char>
where
    OutBuffer<Char>: Extend + AppendCharacter<i8>,
    *mut Char: CopyChars<u8>,
{
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedDoubleArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<Char>::serialize_fixed_array_element_packed_double_elements(this, elements, i, length)
    }
}

impl SerializeFixedArrayElement<FixedArray, { ElementsKind::PACKED_ELEMENTS as u8 }, false>
    for FastJsonStringifier<u8>
{
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::serialize_fixed_array_element_packed_elements_no_with_interrupt_checks(
            this, elements, i, length,
        )
    }
}

impl SerializeFixedArrayElement<FixedArray, { ElementsKind::PACKED_ELEMENTS as u8 }, true> for FastJsonStringifier<u8> {
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u8>::serialize_fixed_array_element_packed_elements_with_interrupt_checks(
            this, elements, i, length,
        )
    }
}

impl<const N: bool, Char: Copy> SerializeFixedArrayElement<FixedArray, { ElementsKind::PACKED_SMI_ELEMENTS as u8 }, N>
    for FastJsonStringifier<Char>
where
    OutBuffer<Char>: Extend + AppendCharacter<i8>,
    *mut Char: CopyChars<u8>,
{
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<Char>::serialize_fixed_array_element_packed_smi_elements(this, elements, i, length)
    }
}

impl SerializeFixedArrayElement<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }, false>
    for FastJsonStringifier<u16>
{
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::serialize_fixed_array_element_holey_elements_no_with_interrupt_checks(
            this, elements, i, length,
        )
    }
}

impl SerializeFixedArrayElement<FixedArray, { ElementsKind::HOLEY_ELEMENTS as u8 }, true> for FastJsonStringifier<u16> {
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::serialize_fixed_array_element_holey_elements_with_interrupt_checks(
            this, elements, i, length,
        )
    }
}

impl SerializeFixedArrayElement<FixedArray, { ElementsKind::PACKED_ELEMENTS as u8 }, false>
    for FastJsonStringifier<u16>
{
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::serialize_fixed_array_element_packed_elements_no_with_interrupt_checks(
            this, elements, i, length,
        )
    }
}

impl SerializeFixedArrayElement<FixedArray, { ElementsKind::PACKED_ELEMENTS as u8 }, true>
    for FastJsonStringifier<u16>
{
    #[inline(always)]
    unsafe fn serialize_fixed_array_element(
        this: *mut Self,
        elements: Tagged<FixedArray>,
        i: u32,
        length: u32,
    ) -> FastJsonStringifierResult {
        FastJsonStringifier::<u16>::serialize_fixed_array_element_packed_elements_with_interrupt_checks(
            this, elements, i, length,
        )
    }
}

pub trait AppendEscapedChar<SrcChar>: Sized {
    unsafe fn append_escaped_char(
        this: *mut Self,
        chars: *const SrcChar,
        length: usize,
        i: usize,
        uncopied_src_index: usize,
    ) -> usize;
}

impl<Char: Copy> AppendEscapedChar<u8> for FastJsonStringifier<Char>
where
    *mut Char: CopyChars<u8>,
{
    #[inline(always)]
    unsafe fn append_escaped_char(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        i: usize,
        uncopied_src_index: usize,
    ) -> usize {
        FastJsonStringifier::<Char>::append_escaped_char(this, chars, length, i, uncopied_src_index)
    }
}

impl AppendEscapedChar<u16> for FastJsonStringifier<u16> {
    #[inline(always)]
    unsafe fn append_escaped_char(
        this: *mut Self,
        chars: *const u16,
        length: usize,
        i: usize,
        uncopied_src_index: usize,
    ) -> usize {
        FastJsonStringifier::<u16>::append_escaped_char_u16(this, chars, length, i, uncopied_src_index)
    }
}

pub trait AppendStringSimd<SrcChar>: Sized {
    unsafe fn append_string_simd(
        this: *mut Self,
        chars: *const SrcChar,
        length: usize,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool;
}

impl<Char: Copy> AppendStringSimd<u8> for FastJsonStringifier<Char>
where
    *mut Char: CopyChars<u8>,
{
    #[inline(always)]
    unsafe fn append_string_simd(
        this: *mut Self,
        chars: *const u8,
        length: usize,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool {
        FastJsonStringifier::<Char>::append_string_simd(this, chars, length, no_gc)
    }
}

impl AppendStringSimd<u16> for FastJsonStringifier<u16> {
    #[inline(always)]
    unsafe fn append_string_simd(
        this: *mut Self,
        chars: *const u16,
        length: usize,
        no_gc: *const PerThreadAssertScopeEmpty<false>,
    ) -> bool {
        FastJsonStringifier::<u16>::append_string_simd_u16(this, chars, length, no_gc)
    }
}

pub unsafe fn can_use_fast_stringifier(
    replacer: DirectHandle<UnionHeapNumberBigInt>,
    gap: DirectHandle<Object>,
) -> bool {
    // TODO(pthier): Support gap on fast-path.
    (*V8_FLAGS.p()).json_stringify_fast_path.to_bool()
        && is_undefined_object(replacer.deref_3().base)
        && is_undefined_object(gap.deref_object())
}

pub unsafe fn fast_json_stringify(
    mut isolate: *mut Isolate,
    object: Handle<UnionHeapNumberBigInt>,
) -> MaybeDirectHandle<Object> {
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    rt::object!(one_byte_stringifier = FastJsonStringifier::<u8>::construct(isolate));
    rt::object!(two_byte_stringifier = OptionalU16FastJsonStringifier::construct());
    let mut result =
        FastJsonStringifier::<u8>::serialize_object(one_byte_stringifier, object.deref_3(), &raw const no_gc);
    let mut result_is_one_byte = true;
    if matches!(result, FastJsonStringifierResult::CHANGE_ENCODING) {
        OptionalU16FastJsonStringifier::emplace_isolate_ptr_ref(two_byte_stringifier, &raw mut isolate);
        result = FastJsonStringifier::<u16>::resume_from(
            OptionalU16FastJsonStringifier::arrow_mut(two_byte_stringifier),
            one_byte_stringifier,
            &raw const no_gc,
        );
        result_is_one_byte = false;
    }
    if matches!(result, FastJsonStringifierResult::SUCCESS) {
        if result_is_one_byte {
            let length = FastJsonStringifier::<u8>::result_length(one_byte_stringifier);
            let mut ret_ = DirectHandle::<SeqOneByteString>::new();
            if length > String::MAX_LENGTH as usize {
                let isolate_2 = isolate;
                Isolate::throw(
                    isolate_2,
                    Factory::new_invalid_string_length_error(Isolate::factory(isolate_2)).deref_object(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            assign_return_on_exception!(
                &raw mut ret_,
                FactoryBase::<Factory>::new_raw_one_byte_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    length as u32,
                    AllocationType::Young,
                    AllocationHint::new()
                )
            );
            FastJsonStringifier::<u8>::copy_result_to::<u8>(
                one_byte_stringifier,
                SeqOneByteString::get_chars(ret_.arrow().arrow().arrow(), no_gc),
            );
            return MaybeDirectHandle::from_direct_handle_seq_one_byte_string(ret_);
        } else {
            let one_byte_length = FastJsonStringifier::<u8>::result_length(one_byte_stringifier);
            let two_byte_length = FastJsonStringifier::<u16>::result_length(OptionalU16FastJsonStringifier::arrow_mut(
                two_byte_stringifier,
            ));
            let total_length = one_byte_length.wrapping_add(two_byte_length);
            let mut ret_ = DirectHandle::<SeqTwoByteString>::new();
            if total_length > String::MAX_LENGTH as usize {
                let isolate_2 = isolate;
                Isolate::throw(
                    isolate_2,
                    Factory::new_invalid_string_length_error(Isolate::factory(isolate_2)).deref_object(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            assign_return_on_exception!(
                &raw mut ret_,
                FactoryBase::<Factory>::new_raw_two_byte_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    total_length as u32,
                    AllocationType::Young,
                    AllocationHint::new()
                )
            );
            let chars = SeqTwoByteString::get_chars(ret_.arrow().arrow().arrow(), no_gc);
            if one_byte_length > 0 {
                FastJsonStringifier::<u8>::copy_result_to::<u16>(one_byte_stringifier, chars);
            }
            FastJsonStringifier::<u16>::copy_result_to::<u16>(
                OptionalU16FastJsonStringifier::arrow_mut(two_byte_stringifier),
                chars.add(one_byte_length),
            );
            return MaybeDirectHandle::from_direct_handle_seq_two_byte_string(ret_);
        }
    } else if matches!(result, FastJsonStringifierResult::UNDEFINED) {
        return MaybeDirectHandle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase<Factory>));
    } else if matches!(result, FastJsonStringifierResult::SLOW_PATH) {
        // TODO(pthier): Resume instead of restarting.
        rt::object!(stringifier = JsonStringifier::construct(isolate));
        let undefined = Handle::<UnionHeapNumberBigInt>::from_handle::<Undefined>(
            FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        return JsonStringifier::stringify(
            stringifier,
            object,
            undefined,
            Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(undefined),
        );
    }
    check!(Isolate::has_exception(isolate), c"isolate->has_exception()");
    MaybeDirectHandle::new()
}

pub unsafe fn json_stringify(
    isolate: *mut Isolate,
    object: Handle<UnionHeapNumberBigInt>,
    replacer: Handle<UnionHeapNumberBigInt>,
    gap: Handle<Object>,
) -> MaybeDirectHandle<Object> {
    if can_use_fast_stringifier(
        DirectHandle::<UnionHeapNumberBigInt>::from_handle(replacer),
        DirectHandle::<Object>::from_handle(gap),
    ) {
        fast_json_stringify(isolate, object)
    } else {
        rt::object!(stringifier = JsonStringifier::construct(isolate));
        JsonStringifier::stringify(stringifier, object, replacer, gap)
    }
}
