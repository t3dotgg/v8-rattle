// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-stringifier.cc, src/json/json-stringifier.h

use std::marker::PhantomData;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::KB;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::absl::functional::overload::{Overload255, OverloadSerializeJSPrimitiveWrapperClosure};
use crate::lib::array::array;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::optional::{
    NULLOPT, OptionalDestructBaseTrue, OptionalMoveBaseU16FastJsonStringifier, OptionalZone, __optional_move_base,
    optional, optional_3,
};
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::vector::VectorObjectPair;
use crate::src::base::bounds::{is_in_range, is_in_range_2, is_in_range_u8_u8};
use crate::src::base::logging::{check, cmp_lt_impl, dcheck, unreachable, v8_fatal};
use crate::src::base::macros::round_up_usize;
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::{Vector, array_vector, one_byte_vector_with_length, vector_of_2};
use crate::src::builtins::builtins::Builtin;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, BITS_PER_BYTE, MAX_UINT32, NewJSObjectType, ShouldThrow, TAGGED_SIZE, WhereToStart,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::lib::algorithm::{copy_n_i32, copy_n_usize};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, StackLimitCheck, throw_new_error_2};
use crate::src::execution::protectors::Protectors;
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, indirect_handle};
use crate::src::heap::factory::{CopyChars, Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::NumberCacheMode;
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::numbers::conversions::{
    DOUBLE_TO_RADIX_MAX_CHARS, double_to_radix_string_view, double_to_string_view, double_to_uint32, int_to_string_view,
};
use crate::src::numbers::digits::{INTEGER_SPACE, write_integer};
use crate::src::objects::{heap_object, instance_type};
use crate::src::objects::casting::{cast, try_cast_js_any};
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::descriptor_array::{DescriptorArray, ENTRY, FastIterableState};
use crate::src::objects::elements_kind::{
    ElementsKind, is_double_elements_kind, is_fast_elements_kind, is_holey_elements_kind, is_object_elements_kind,
};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    CAGE, DESCRIPTORS, ELEMENTS, ENTRIES, FIRST, HeapObject, PROPERTIES, PROTOTYPE, TAG, TYPE_AND_BITS,
    is_external_string_heap_object, is_js_array, is_js_function, is_js_object, is_js_object_exact,
    is_js_primitive_wrapper, is_string, is_string_heap_object, is_symbol, is_symbol_heap_object, object_at, type_of,
    word,
};
use crate::src::objects::instance_type::{
    IS_NOT_STRING_MASK, SEQ_ONE_BYTE_STRING_TAG, STRING_REPRESENTATION_AND_ENCODING_MASK, STRING_TAG, is_bigint,
    is_js_proxy, is_js_receiver, is_seq_one_byte_string, is_seq_two_byte_string,
};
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
use crate::src::objects::oddball::{Oddball, Undefined, is_boolean};
use crate::src::objects::oddball_predicates::{
    is_exception_hole_object, is_false, is_null, is_the_hole_object, is_the_hole_tagged, is_true, is_true_object,
    is_undefined, is_undefined_object,
};
use crate::src::objects::ordered_hash_table::OrderedHashSet;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE, PropertyCellType, PropertyDetails, PropertyLocation};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::memset_tagged;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    CallWithStr, CallWithStrExternalTwoByteString, ConsString, ExternalOneByteString, ExternalTwoByteString,
    FlatContent, InternalizedString, SeqOneByteString, SeqTwoByteString, SlicedString, String, StringEncoding,
    ThinString,
};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::union::{JSAny, JSPrototype, Number, UnionStringFixedArrayBase};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::memcopy::{
    BLOCK, copy_block, copy_chars_i8_u16, copy_chars_u16_u16, copy_chars_u8_u16_2, copy_chars_u8_u8, is_on_one_page,
    mem_move,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::highway::src::hwy::ops::generic_ops::{eq, lt};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    all_false, and, find_known_first_true, load_u, or_mask128, set_u16, set_u8, store_u,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::property_details::PropertyKind};

pub static JSON_STRINGIFIER_ZONE_NAME: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"json-stringifier-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonStringifier {
    pub isolate: Ptr<Isolate>,
    pub encoding: StringEncoding,
    pub property_list: Handle_2<FixedArray>,
    pub replacer_function: Handle_2<JSReceiver>,
    pub one_byte_ptr: Ptr<u8>,
    pub gap: Ptr<u16>,
    pub two_byte_ptr: Ptr<u16>,
    pub part_ptr: Ptr<rt::c_void>,
    pub indent: i32,
    pub part_length: usize,
    pub current_index: usize,
    pub stack_nesting_level: i32,
    pub overflowed: bool,
    pub need_stack: bool,
    pub stack: VectorObjectPair,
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
    pub current_index: Ptr<usize>,
    pub start: Ptr<DestChar>,
    pub cursor: Ptr<DestChar>,
}

impl<DestChar: Copy> NoExtendBuilder<DestChar> {
    #[inline]
    pub unsafe fn new(start: Ptr<DestChar>, current_index: Ptr<usize>) -> Self {
        Self { current_index, start, cursor: start }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.current_index.m() = (*self.current_index).wrapping_add(rt::ptr_diff(self.cursor, self.start) as usize);
    }

    #[inline(always)]
    pub unsafe fn append(&self, c: DestChar) {
        let v = self.cursor;
        self.m().cursor = v.add(1);
        *v.m() = c;
    }

    #[inline(always)]
    pub unsafe fn append_string(&self, str_: string_view)
    where
        *mut DestChar: CopyChars<u8>,
    {
        self.append_chars(Vector::with_data(str_.data().cast(), str_.length()), str_.length());
    }

    /// Appends all of the chars from the provided span, but only increases the
    /// cursor by `length`. This allows oversizing the span to the nearest
    /// convenient multiple, allowing CopyChars to run slightly faster.
    #[inline(always)]
    pub unsafe fn append_chars(&self, chars: Vector<u8>, length: usize)
    where
        *mut DestChar: CopyChars<u8>,
    {
        // DCHECK_GE(chars.size(), length);
        <*mut DestChar as CopyChars<u8>>::copy_chars(self.cursor.raw(), chars.begin().raw(), chars.size());
        self.m().cursor = self.cursor.add(length);
    }

    #[inline(always)]
    pub unsafe fn append_substring<SrcChar: Copy>(&self, src: Ptr<SrcChar>, from: usize, to: usize)
    where
        *mut DestChar: CopyChars<SrcChar>,
    {
        if from == to {
            return;
        }
        // DCHECK_LT(from, to);
        let count = to.wrapping_sub(from);
        <*mut DestChar as CopyChars<SrcChar>>::copy_chars(self.cursor.raw(), src.add(from).raw(), count);
        self.m().cursor = self.cursor.add(count);
    }
}

impl NoExtendBuilder<u8> {
    #[inline(always)]
    pub unsafe fn append_c_string(&self, s: Ptr<i8>) {
        let mut u = s.cast::<u8>();
        while *u != 0 {
            self.append(*u);
            u = u.add(1);
        }
    }
}

impl NoExtendBuilder<u16> {
    #[inline(always)]
    pub unsafe fn append_c_string(&self, s: Ptr<i8>) {
        let mut u = s.cast::<u8>();
        while *u != 0 {
            self.append(*u as u16);
            u = u.add(1);
        }
    }
}

impl<DestChar: Copy> rt::Destroy for NoExtendBuilder<DestChar> {
    #[inline(always)]
    unsafe fn destroy(this: *mut NoExtendBuilder<DestChar>) { NoExtendBuilder::<DestChar>::destroy(&*this) }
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
    pub isolate: Ptr<Isolate>,
    pub keys: [u32; SimplePropertyKeyCache::SIZE],
}

impl SimplePropertyKeyCache {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.clear();
        isolate.main_thread_local_heap().add_gc_epilogue_callback(
            Some(Self::update_pointers_callback_plain),
            self.p().cast(),
            GCCallbacksInSafepoint::ALL,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate
            .main_thread_local_heap()
            .remove_gc_epilogue_callback(Some(Self::update_pointers_callback_plain), self.p().cast());
    }

    #[inline]
    pub unsafe fn try_insert(&self, string: Tagged<String>) {
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        if string.map().base.base.eq(roots.internalized_one_byte_string_map().base.base.base) {
            *self.keys.p().cast::<u32>().add(self.get_index(string)).m() = self.maybe_compress(string);
        }
    }

    #[inline]
    pub unsafe fn contains(&self, string: Tagged<String>) -> bool {
        *self.keys.p().cast::<u32>().add(self.get_index(string)) == self.maybe_compress(string)
    }

    #[inline]
    pub unsafe fn get_index(&self, string: Tagged<String>) -> usize {
        // Short strings are 16 bytes long in pointer-compression builds, so the
        // lower four bits of the pointer may not provide much entropy.
        (string.base.base.ptr() >> 4) & Self::INDEX_MASK
    }

    #[inline]
    pub unsafe fn maybe_compress(&self, string: Tagged<String>) -> u32 {
        V8HeapCompressionScheme::compress_object(string.base.base.ptr())
    }

    #[inline]
    pub unsafe fn clear(&self) {
        memset_tagged(self.keys.p().cast(), TaggedUnion::from_tagged_smi(Smi::zero()), Self::SIZE);
    }

    #[inline]
    pub unsafe fn update_pointers_callback(cache: Ptr<rt::c_void>) { cache.cast::<Self>().clear(); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_pointers_callback_plain(p0: *mut rt::c_void) { Self::update_pointers_callback(Ptr::new(p0)) }

    pub const SIZE_BITS: usize = 6;

    pub const SIZE: usize = (1i32 << Self::SIZE_BITS) as usize;

    pub const INDEX_MASK: usize = Self::SIZE - 1;
}

impl JsonStringifier {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.one_byte_ptr != self.one_byte_array.p().cast() {
            if !self.one_byte_ptr.is_null() {
                rt::operator_delete_array(self.one_byte_ptr.cast::<rt::c_void>());
            }
        }
        if !self.two_byte_ptr.is_null() {
            if !self.two_byte_ptr.is_null() {
                rt::operator_delete_array(self.two_byte_ptr.cast::<rt::c_void>());
            }
        }
        delete_array(self.gap);
        self.key_cache.destroy();
        self.stack.destroy();
    }

    /// Entry point to serialize the object.
    #[inline(always)]
    pub unsafe fn serialize_object(&self, obj: Handle<JSAny>) -> JsonStringifierResult {
        self.serialize__no_deferred_string_key(obj, false, Handle::from_handle(self.factory().empty_string()))
    }

    /// Serialize an array element.
    /// The index may serve as argument for the toJSON function.
    #[inline(always)]
    pub unsafe fn serialize_element(
        &self,
        isolate: Ptr<Isolate>,
        object: Handle<JSAny>,
        i: i32,
    ) -> JsonStringifierResult {
        self.serialize__no_deferred_string_key(
            object,
            false,
            Handle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(i).base), isolate),
        )
    }

    /// Serialize an object property.
    /// The key may or may not be serialized depending on the property.
    /// The key may also serve as argument for the toJSON function.
    #[inline(always)]
    // DCHECK(!deferred_key.is_null());
    pub unsafe fn serialize_property(
        &self,
        object: Handle<JSAny>,
        deferred_comma: bool,
        deferred_key: Handle_2<String>,
    ) -> JsonStringifierResult {
        self.serialize__deferred_string_key(object, deferred_comma, Handle::from_handle(deferred_key))
    }

    #[inline(always)]
    pub unsafe fn append_i8<DestChar: Copy>(&self, c: i8) {
        // DCHECK_EQ(encoding == String::ONE_BYTE_ENCODING, sizeof(DestChar) == 1);
        if size_of::<DestChar>() == 1 {
            // DCHECK_EQ(String::ONE_BYTE_ENCODING, encoding);
            *self
                .one_byte_ptr
                .add({
                    let v = self.current_index;
                    self.m().current_index = v.wrapping_add(1);
                    v
                })
                .m() = c as u8;
        } else {
            // DCHECK_EQ(String::TWO_BYTE_ENCODING, encoding);
            // Make sure to use unsigned extension even when SrcChar == char.
            *self
                .two_byte_ptr
                .add({
                    let v = self.current_index;
                    self.m().current_index = v.wrapping_add(1);
                    v
                })
                .m() = c as u8 as u16;
        }
        if self.current_index == self.part_length {
            self.extend();
        }
    }

    #[inline(always)]
    pub unsafe fn append<DestChar: Copy>(&self, c: u8) {
        // DCHECK_EQ(encoding == String::ONE_BYTE_ENCODING, sizeof(DestChar) == 1);
        if size_of::<DestChar>() == 1 {
            // DCHECK_EQ(String::ONE_BYTE_ENCODING, encoding);
            *self
                .one_byte_ptr
                .add({
                    let v = self.current_index;
                    self.m().current_index = v.wrapping_add(1);
                    v
                })
                .m() = c;
        } else {
            // DCHECK_EQ(String::TWO_BYTE_ENCODING, encoding);
            // Make sure to use unsigned extension even when SrcChar == char.
            *self
                .two_byte_ptr
                .add({
                    let v = self.current_index;
                    self.m().current_index = v.wrapping_add(1);
                    v
                })
                .m() = c as u16;
        }
        if self.current_index == self.part_length {
            self.extend();
        }
    }

    #[inline(always)]
    pub unsafe fn append_u16<DestChar: Copy>(&self, c: u16) {
        // DCHECK_EQ(encoding == String::ONE_BYTE_ENCODING, sizeof(DestChar) == 1);
        if size_of::<DestChar>() == 1 {
            // DCHECK_EQ(String::ONE_BYTE_ENCODING, encoding);
            *self
                .one_byte_ptr
                .add({
                    let v = self.current_index;
                    self.m().current_index = v.wrapping_add(1);
                    v
                })
                .m() = c as u8;
        } else {
            // DCHECK_EQ(String::TWO_BYTE_ENCODING, encoding);
            // Make sure to use unsigned extension even when SrcChar == char.
            *self
                .two_byte_ptr
                .add({
                    let v = self.current_index;
                    self.m().current_index = v.wrapping_add(1);
                    v
                })
                .m() = c;
        }
        if self.current_index == self.part_length {
            self.extend();
        }
    }

    #[inline(always)]
    pub unsafe fn append_c_string_literal<const N: usize>(&self, literal: Ptr<[i8; N]>) {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        if length == 1 {
            self.append_character(literal[0] as u8);
            return;
        }
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) && self.current_part_can_fit(N) {
            let chars = literal.cast::<u8>();
            copy_chars_u8_u8(self.one_byte_ptr.add(self.current_index).raw(), chars.raw(), length);
            self.m().current_index = self.current_index.wrapping_add(length);
            if self.current_index == self.part_length {
                self.extend();
            }
            // DCHECK(has_valid_current_index());
            return;
        }
        self.append_c_string_i8(literal.cast());
    }

    #[inline]
    pub unsafe fn append_substring_by_copy<SrcChar: Copy>(&self, src: Ptr<SrcChar>, count: usize)
    where
        *mut u8: CopyChars<SrcChar>,
        *mut u16: CopyChars<SrcChar>,
    {
        // DCHECK(current_part_can_fit(count + 1));
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            if size_of::<SrcChar>() == 1 {
                <*mut u8 as CopyChars<SrcChar>>::copy_chars(
                    self.one_byte_ptr.add(self.current_index).raw(),
                    src.raw(),
                    count,
                );
            } else {
                self.change_encoding();
                <*mut u16 as CopyChars<SrcChar>>::copy_chars(
                    self.two_byte_ptr.add(self.current_index).raw(),
                    src.raw(),
                    count,
                );
            }
        } else {
            <*mut u16 as CopyChars<SrcChar>>::copy_chars(
                self.two_byte_ptr.add(self.current_index).raw(),
                src.raw(),
                count,
            );
        }
        self.m().current_index = self.current_index.wrapping_add(count);
        // DCHECK_LE(current_index, part_length);
    }

    #[inline(never)]
    pub unsafe fn append_substring<SrcChar: Copy>(&self, src: Ptr<SrcChar>, from: usize, to: usize)
    where
        *mut u8: CopyChars<SrcChar>,
        *mut u16: CopyChars<SrcChar>,
    {
        if from == to {
            return;
        }
        // DCHECK_LT(from, to);
        let count = to.wrapping_sub(from);
        while !self.current_part_can_fit(count.wrapping_add(1)) {
            self.extend();
            if self.overflowed {
                return;
            }
        }
        self.append_substring_by_copy(src.add(from), count);
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_with_interrupt_check<const KIND: u8, T: Copy>(
        &self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: Ptr<u32>,
    ) -> JsonStringifierResult
    where
        Self: SerializeFixedArrayElement<T, KIND>,
    {
        let interrupt_check = StackLimitCheck::new(self.isolate);
        let interrupt_length: u32 = 4000;
        let mut limit = length.min(interrupt_length);
        let is_holey = true;
        let bailout_on_hole: bool =
            if is_holey { !can_fast_serialize_js_array(self.isolate, array.deref()) } else { true };
        let mut i: u32 = 0;
        loop {
            while i < limit {
                let result = <Self as SerializeFixedArrayElement<T, KIND>>::serialize_fixed_array_element(
                    self,
                    cast::<T, FixedArrayBase, _, Tagged<T>>(array.elements()),
                    i,
                    array.deref(),
                    bailout_on_hole,
                );
                if !matches!(result, JsonStringifierResult::SUCCESS) {
                    *slow_path_index.m() = i;
                    return result;
                }
                i += 1;
            }
            if i >= length {
                return JsonStringifierResult::SUCCESS;
            }
            // DCHECK_LT(limit, kMaxAllowedFastPackedLength);
            limit = length.min(limit.wrapping_add(interrupt_length));
            if interrupt_check.interrupt_requested(InterruptLevel::AnyEffect)
                && is_exception_hole_object(self.isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect))
            {
                return JsonStringifierResult::EXCEPTION;
            }
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_with_interrupt_check_2<const KIND: u8, T: Copy>(
        &self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: Ptr<u32>,
    ) -> JsonStringifierResult
    where
        Self: SerializeFixedArrayElement_2<T, KIND>,
    {
        let interrupt_check = StackLimitCheck::new(self.isolate);
        let interrupt_length: u32 = 4000;
        let mut limit = length.min(interrupt_length);
        let is_holey = false;
        let bailout_on_hole: bool =
            if is_holey { !can_fast_serialize_js_array(self.isolate, array.deref()) } else { true };
        let mut i: u32 = 0;
        loop {
            while i < limit {
                <Self as SerializeFixedArrayElement_2<T, KIND>>::serialize_fixed_array_element(
                    self,
                    cast::<T, FixedArrayBase, _, Tagged<T>>(array.elements()),
                    i,
                    array.deref(),
                    bailout_on_hole,
                );
                // DCHECK_EQ(result, SUCCESS);
                i += 1;
            }
            if i >= length {
                return JsonStringifierResult::SUCCESS;
            }
            // DCHECK_LT(limit, kMaxAllowedFastPackedLength);
            limit = length.min(limit.wrapping_add(interrupt_length));
            if interrupt_check.interrupt_requested(InterruptLevel::AnyEffect)
                && is_exception_hole_object(self.isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect))
            {
                return JsonStringifierResult::EXCEPTION;
            }
        }
    }

    /// Returns whether any escape sequences were used.
    #[inline(always)]
    pub unsafe fn serialize_string_unchecked_<SrcChar: Copy, DestChar: Copy>(
        src: Vector<SrcChar>,
        dest: Ptr<NoExtendBuilder<DestChar>>,
    ) -> bool
    where
        *mut DestChar: CopyChars<SrcChar>,
    {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        // DCHECK(sizeof(DestChar) >= sizeof(SrcChar));
        let required_escaping = false;
        let uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            src.index(i);
            i = i.wrapping_add(1);
        }
        dest.append_substring::<SrcChar>(src.data(), uncopied_src_index, src.size());
        required_escaping
    }

    /// Returns whether any escape sequences were used.
    #[inline(always)]
    pub unsafe fn serialize_string__u8<DestChar: Copy>(
        &self,
        string: Tagged<String>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> bool
    where
        Self: SerializeStringUnchecked<DestChar>,
    {
        let mut required_escaping = false;
        self.append::<DestChar>(b'"');
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = string.get_char_vector(no_gc);
        if self.escaped_length_if_current_part_fits(vector.size()) {
            rt::scoped!(
                NoExtendBuilder<DestChar>,
                no_extend = NoExtendBuilder::new(
                    self.part_ptr.cast::<DestChar>().add(self.current_index),
                    self.current_index.p()
                )
            );
            required_escaping =
                <Self as SerializeStringUnchecked<DestChar>>::serialize_string_unchecked_(vector, no_extend.p());
        } else {
            // DCHECK(encoding == String::TWO_BYTE_ENCODING || (string->is_flat() &&
            //     String::is_one_byte_representation_underneath(string)));
            let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                let c = *vector.at(i);
                if !do_not_escape(c) {
                    if size_of::<u8>() != 1 && is_in_range_u8_u8(c, 0, 255) {
                        // The current character is a surrogate.
                        required_escaping = true;
                        self.append_substring(vector.data(), uncopied_src_index, i);
                        rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
                        let double_to_radix_buffer = array_vector(double_to_radix_chars);
                        if c as i32 <= 0xDBFF {
                            // The current character is a leading surrogate.
                            if i.wrapping_add(1) < vector.size() {
                                // There is a next character.
                                let next = *vector.at(i.wrapping_add(1));
                                if is_in_range_u8_u8(next, 0, 255) {
                                    // The next character is a trailing surrogate, meaning this is a
                                    // surrogate pair.
                                    self.append::<DestChar>(c);
                                    self.append::<DestChar>(next);
                                    i += 1;
                                } else {
                                    // The next character is not a trailing surrogate. Thus, the
                                    // current character is a lone leading surrogate.
                                    self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"\\u\0")));
                                    let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                    self.append_string(hex);
                                }
                            } else {
                                // There is no next character. Thus, the current character is a
                                // lone leading surrogate.
                                self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"\\u\0")));
                                let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                self.append_string(hex);
                            }
                        } else {
                            // The current character is a lone trailing surrogate. (If it had
                            // been preceded by a leading surrogate, we would've ended up in the
                            // other branch earlier on, and the current character would've been
                            // handled as part of the surrogate pair already.)
                            self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"\\u\0")));
                            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                            self.append_string(hex);
                        }
                        uncopied_src_index = i.wrapping_add(1);
                    } else {
                        required_escaping = true;
                        self.append_substring(vector.data(), uncopied_src_index, i);
                        // DCHECK_LT(c, 0x60);
                        self.append_c_string_i8(
                            (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
                        );
                        uncopied_src_index = i.wrapping_add(1);
                    }
                }
                i = i.wrapping_add(1);
            }
            self.append_substring(vector.data(), uncopied_src_index, vector.size());
        }
        self.append::<DestChar>(b'"');
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn serialize_string_<SrcChar: Copy, DestChar: Copy>(
        &self,
        string: Tagged<String>,
        no_gc: Ptr<DisallowGarbageCollection>,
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
        let vector = <String as GetCharVector<SrcChar>>::get_char_vector(&string, no_gc);
        if self.escaped_length_if_current_part_fits(vector.size()) {
            rt::scoped!(
                NoExtendBuilder<DestChar>,
                no_extend = NoExtendBuilder::new(
                    self.part_ptr.cast::<DestChar>().add(self.current_index),
                    self.current_index.p()
                )
            );
            required_escaping = Self::serialize_string_unchecked_(vector, no_extend.p());
        } else {
            // DCHECK(encoding == String::TWO_BYTE_ENCODING || (string->is_flat() &&
            //     String::is_one_byte_representation_underneath(string)));
            let uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                vector.at(i);
                i = i.wrapping_add(1);
            }
            self.append_substring(vector.data(), uncopied_src_index, vector.size());
        }
        required_escaping
    }

    /// Returns whether any escape sequences were used.
    pub unsafe fn serialize_string<const RAW_JSON: bool>(&self, mut object: Handle_2<String>) -> bool
    where
        Self: SerializeString<u8, u8, RAW_JSON>
            + SerializeString<u8, u16, RAW_JSON>
            + SerializeString<u16, u16, RAW_JSON>,
    {
        object = String::flatten_isolate_string_handle(self.isolate, object, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        let string = object.deref();
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            if String::is_one_byte_representation_underneath(string) {
                return <Self as SerializeString<u8, u8, RAW_JSON>>::serialize_string_(self, string, no_gc.p());
            } else {
                self.change_encoding();
            }
        }
        // DCHECK_EQ(encoding, String::TWO_BYTE_ENCODING);
        if String::is_one_byte_representation_underneath(string) {
            <Self as SerializeString<u8, u16, RAW_JSON>>::serialize_string_(self, string, no_gc.p())
        } else {
            <Self as SerializeString<u16, u16, RAW_JSON>>::serialize_string_(self, string, no_gc.p())
        }
    }

    #[inline(always)]
    pub unsafe fn append_character(&self, c: u8) {
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            self.append::<u8>(c);
        } else {
            self.append::<u16>(c);
        }
    }

    #[inline(always)]
    pub unsafe fn append_c_string_i8(&self, mut s: Ptr<i8>) {
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            while *s != 0 {
                self.append_i8::<u8>(*s);
                s = s.add(1);
            }
        } else {
            while *s != 0 {
                self.append_i8::<u16>(*s);
                s = s.add(1);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn append_c_string_u16(&self, mut s: Ptr<u16>) {
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            while *s != 0 {
                self.append_u16::<u8>(*s);
                s = s.add(1);
            }
        } else {
            while *s != 0 {
                self.append_u16::<u16>(*s);
                s = s.add(1);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn append_string(&self, s: string_view) {
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            for c in rt::values(s.begin().__i, s.end().__i) {
                self.append_i8::<u8>(c);
            }
        } else {
            for c in rt::values(s.begin().__i, s.end().__i) {
                self.append_i8::<u16>(c);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn current_part_can_fit(&self, length: usize) -> bool {
        self.part_length.wrapping_sub(self.current_index) > length
    }

    /// We make a rough estimate to find out if the current string can be
    /// serialized without allocating a new string part. The worst case length of
    /// an escaped character is 6. Shifting the remaining string length left by 3
    /// is a more pessimistic estimate, but faster to calculate.
    #[inline(always)]
    pub unsafe fn escaped_length_if_current_part_fits(&self, length: usize) -> bool {
        if length > Self::MAX_PART_LENGTH {
            return false;
        }
        const { assert!(Self::MAX_PART_LENGTH <= (String::MAX_LENGTH >> 3) as usize) };
        // This shift will not overflow because length is already less than the
        // maximum part length.
        self.current_part_can_fit(length << 3)
    }

    #[inline]
    pub unsafe fn append_string_by_copy(
        &self,
        string: Tagged<String>,
        length: usize,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        // DCHECK_EQ(length, string->length());
        // DCHECK(encoding == String::TWO_BYTE_ENCODING || (string->is_flat() &&
        //     String::is_one_byte_representation_underneath(string)));
        rt::dcheck!(self.current_part_can_fit(length.wrapping_add(1)));
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            if String::is_one_byte_representation_underneath(string) {
                copy_chars_u8_u8(
                    self.one_byte_ptr.add(self.current_index).raw(),
                    string.get_char_vector(no_gc).begin().raw(),
                    length,
                );
            } else {
                self.change_encoding();
                copy_chars_u16_u16(
                    self.two_byte_ptr.add(self.current_index).raw(),
                    string.get_char_vector_u16(no_gc).begin().raw(),
                    length,
                );
            }
        } else if String::is_one_byte_representation_underneath(string) {
            copy_chars_u8_u16_2(
                self.two_byte_ptr.add(self.current_index).raw(),
                string.get_char_vector(no_gc).begin().raw(),
                length,
            );
        } else {
            copy_chars_u16_u16(
                self.two_byte_ptr.add(self.current_index).raw(),
                string.get_char_vector_u16(no_gc).begin().raw(),
                length,
            );
        }
        self.m().current_index = self.current_index.wrapping_add(length);
        rt::dcheck!(self.current_index <= self.part_length);
    }

    #[inline(never)]
    pub unsafe fn append_string_string(&self, string_handle: Handle_2<String>) {
        let no_gc = DisallowGarbageCollection::new();
        let string = string_handle.deref();
        let representation_ok = matches!(self.encoding, StringEncoding::TWO_BYTE_ENCODING)
            || (string.is_flat() && String::is_one_byte_representation_underneath(string));
        if representation_ok {
            let length = string.length() as usize;
            while !self.current_part_can_fit(length + 1) {
                self.extend();
                if self.overflowed {
                    return;
                }
            }
            self.append_string_by_copy(string, length, no_gc.p());
            return;
        }
        self.serialize_string::<true>(string_handle);
    }

    #[inline(always)]
    pub unsafe fn serialize_heap_number(&self, object: DirectHandle<HeapNumber>) -> JsonStringifierResult {
        self.serialize_double(object.value())
    }

    #[inline(always)]
    pub unsafe fn indent(&self) { self.m().indent = self.indent.wrapping_add(1); }

    #[inline(always)]
    pub unsafe fn unindent(&self) { self.m().indent = self.indent.wrapping_sub(1); }

    /// The prefix and postfix count do NOT include the starting and
    /// closing lines of the error message.
    pub const CIRCULAR_ERROR_MESSAGE_PREFIX_COUNT: i32 = 2;

    pub const CIRCULAR_ERROR_MESSAGE_POSTFIX_COUNT: i32 = 1;

    pub const INITIAL_PART_LENGTH: usize = 2048;

    pub const MAX_PART_LENGTH: usize = 16 * 1024;

    pub const PART_LENGTH_GROWTH_FACTOR: usize = 2;

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate.factory() }
}

impl rt::Destroy for JsonStringifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonStringifier) { JsonStringifier::destroy(&*this) }
}

pub const JSON_ESCAPE_TABLE_ENTRY_SIZE: i32 = 8;

/// Translation table to escape Latin1 characters.
/// Table entries start at a multiple of 8 and are null-terminated.
pub static JSON_ESCAPE_TABLE: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(b"\\u0000\0 \\u0001\0 \\u0002\0 \\u0003\0 \\u0004\0 \\u0005\0 \\u0006\0 \\u0007\0 \\b\0     \\t\0     \\n\0     \\u000b\0 \\f\0     \\r\0     \\u000e\0 \\u000f\0 \\u0010\0 \\u0011\0 \\u0012\0 \\u0013\0 \\u0014\0 \\u0015\0 \\u0016\0 \\u0017\0 \\u0018\0 \\u0019\0 \\u001a\0 \\u001b\0 \\u001c\0 \\u001d\0 \\u001e\0 \\u001f\0  \0      !\0      \\\"\0     #\0      $\0      %\0      &\0      '\0      (\0      )\0      *\0      +\0      ,\0      -\0      .\0      /\0      0\0      1\0      2\0      3\0      4\0      5\0      6\0      7\0      8\0      9\0      :\0      ;\0      <\0      =\0      >\0      ?\0      @\0      A\0      B\0      C\0      D\0      E\0      F\0      G\0      H\0      I\0      J\0      K\0      L\0      M\0      N\0      O\0      P\0      Q\0      R\0      S\0      T\0      U\0      V\0      W\0      X\0      Y\0      Z\0      [\0      \\\\\0     ]\0      ^\0      _\0      \0".as_ptr() as *mut i8));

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

#[inline]
pub unsafe fn do_not_escape(c: u8) -> bool {
    // https://tc39.es/ecma262/#table-json-single-character-escapes
    *JSON_DO_NOT_ESCAPE_FLAG_TABLE.p().cast::<bool>().offset(c as isize)
}

rt::forward!(u8 as DoNotEscape: do_not_escape(c: Self) -> bool = do_not_escape);

#[inline]
pub unsafe fn do_not_escape_u16(c: u16) -> bool {
    // https://tc39.es/ecma262/#table-json-single-character-escapes
    (c >= 0x20 && c <= 0x21) || (c >= 0x23 && c != 0x5C && (c < 0xD800 || c > 0xDFFF))
}

rt::forward!(u16 as DoNotEscape: do_not_escape(c: Self) -> bool = do_not_escape_u16);

/// Checks if characters need escaping in a packed input.
#[inline]
pub unsafe fn needs_escape_u8_u32(input: u32) -> bool {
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
pub unsafe fn needs_escape_u8_usize(input: usize) -> bool {
    let mask_0x01: usize = usize::MAX / u8::MAX as usize;
    let mask_0x20: usize = usize::MAX / u8::MAX as usize * 0x20;
    let mask_0x22: usize = usize::MAX / u8::MAX as usize * 0x22;
    let mask_0x5c: usize = usize::MAX / u8::MAX as usize * 0x5c;
    let mask_msb: usize = (usize::MAX / u8::MAX as usize) << (size_of::<u8>() * BITS_PER_BYTE as usize - 1);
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
pub unsafe fn needs_escape_u16_u32(input: u32) -> bool {
    let mask_0x01: u32 = u32::MAX / u16::MAX as u32;
    let mask_0x20: u32 = u32::MAX / u16::MAX as u32 * 0x20;
    let mask_0x22: u32 = u32::MAX / u16::MAX as u32 * 0x22;
    let mask_0x5c: u32 = u32::MAX / u16::MAX as u32 * 0x5c;
    let mask_msb: u32 = (u32::MAX / u16::MAX as u32) << (size_of::<u16>() * BITS_PER_BYTE as usize - 1);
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
    let mask_0xd800: u32 = u32::MAX / u16::MAX as u32 * 0xd800;
    let mask_0xf800: u32 = u32::MAX / u16::MAX as u32 * 0xf800;
    let has_surrogate = ((input & mask_0xf800) ^ mask_0xd800).wrapping_sub(mask_0x01) & input & mask_msb;
    result |= has_surrogate;
    result != 0
}

#[inline]
pub unsafe fn needs_escape_u16_usize(input: usize) -> bool {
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

rt::forward!(u32 as NeedsEscape<u8>: needs_escape(input: Self) -> bool = needs_escape_u8_u32);
rt::forward!(usize as NeedsEscape<u8>: needs_escape(input: Self) -> bool = needs_escape_u8_usize);
rt::forward!(u32 as NeedsEscape<u16>: needs_escape(input: Self) -> bool = needs_escape_u16_u32);
rt::forward!(usize as NeedsEscape<u16>: needs_escape(input: Self) -> bool = needs_escape_u16_usize);

// LINT.ThenChange(/src/objects/string.cc:StringDoesNotContainEscapeCharacters)

pub unsafe fn do_not_escape_str(chars: Ptr<u8>, length: usize, no_gc: DisallowGarbageCollection) -> bool {
    let mut no_escape = true;
    let mut i: usize = 0;
    while i.wrapping_add(size_of::<u32>() - 1) < length {
        let packed = read_unaligned_value::<u32>(chars.add(i).raw() as usize);
        if needs_escape_u8_u32(packed) {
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

pub unsafe fn is_fast_key(key: Tagged<String>, no_gc: Ptr<DisallowGarbageCollection>) -> bool {
    let mut length = key.length();
    let extra_length: i32 = 4; // optional comma + 2x double quote + colon
    if length.wrapping_add(extra_length as u32) > String::MAX_LENGTH {
        return false;
    }
    key.dispatch_to_specific_type(Ptr::to(
        &mut Overload255::<IsFastKeyClosure_2, IsFastKeyClosure_3>::new_is_fast_key_closure(
            IsFastKeyClosure_2 { no_gc, length: length.p() },
            IsFastKeyClosure_3 { length: length.p(), no_gc },
            IsFastKeyClosure { _empty: 0 },
        ),
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFastKeyClosure_2 {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub length: Ptr<u32>,
}

impl IsFastKeyClosure_2 {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<SeqOneByteString>) -> bool {
        let chars = str_.get_chars(*self.no_gc);
        do_not_escape_str(chars, *self.length as usize, *self.no_gc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFastKeyClosure_3 {
    pub length: Ptr<u32>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
}

impl IsFastKeyClosure_3 {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<ExternalOneByteString>) -> bool {
        let chars = str_.get_chars();
        do_not_escape_str(chars, *self.length as usize, *self.no_gc)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFastKeyClosure {
    pub _empty: u8,
}

impl IsFastKeyClosure {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<String>) -> bool { false }
}

pub unsafe fn can_fast_serialize_js_array(isolate: Ptr<Isolate>, object: Tagged<JSArray>) -> bool {
    // If the no elements protector is intact, Array.prototype and
    // Object.prototype are guaranteed to not have elements in any native context.
    if !Protectors::is_no_elements_intact(isolate) {
        return false;
    }
    let map = object.map();
    let native_context = map.map().native_context();
    let proto = map.prototype().base;
    native_context.get_no_cell(ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as i32).eq(proto.base)
}

#[inline(always)]
pub unsafe fn can_fast_serialize_js_object(raw_object: Tagged<JSObject>, isolate: Ptr<Isolate>) -> bool {
    if is_custom_elements_receiver_map(raw_object.map()) {
        return false;
    }
    if !raw_object.has_fast_properties() {
        return false;
    }
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let elements = raw_object.elements();
    elements.base.base.eq(roots.empty_fixed_array().base.base.base)
        || elements.base.base.eq(roots.empty_slow_element_dictionary().base.base.base)
}

impl JsonStringifier {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().encoding = StringEncoding::ONE_BYTE_ENCODING;
        self.m().property_list = Handle_2::<FixedArray>::new();
        self.m().replacer_function = Handle_2::<JSReceiver>::new();
        self.m().gap = Ptr::null();
        self.m().two_byte_ptr = Ptr::null();
        self.m().indent = 0;
        self.m().part_length = Self::INITIAL_PART_LENGTH;
        self.m().current_index = 0;
        self.m().stack_nesting_level = 0;
        self.m().overflowed = false;
        self.m().need_stack = false;
        self.m().stack = VectorObjectPair::new();
        self.key_cache.construct(isolate);
        self.m().one_byte_ptr = self.one_byte_array.p().cast();
        self.m().part_ptr = self.one_byte_ptr.cast();
    }

    pub unsafe fn stringify(
        &self,
        object: Handle<JSAny>,
        replacer: Handle<JSAny>,
        gap: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        if !self.initialize_replacer(replacer) {
            check!(self.isolate.has_exception(), c"isolate_->has_exception()");
            return MaybeDirectHandle::new();
        }
        if !is_undefined_object(gap.deref_object()) && !self.initialize_gap(gap) {
            check!(self.isolate.has_exception(), c"isolate_->has_exception()");
            return MaybeDirectHandle::new();
        }
        let mut result = self.serialize_object(object);
        if matches!(result, JsonStringifierResult::NEED_STACK) {
            self.m().indent = 0;
            self.m().current_index = 0;
            result = self.serialize_object(object);
        }
        if matches!(result, JsonStringifierResult::UNCHANGED) {
            return MaybeDirectHandle::from_handle::<Undefined, _>(self.factory().undefined_value());
        }
        if matches!(result, JsonStringifierResult::SUCCESS) {
            if self.overflowed || self.current_index > String::MAX_LENGTH as usize {
                throw_new_error_2!(self.isolate, new_invalid_string_length_error());
            }
            if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
                return MaybeDirectHandle::from_handle::<String, _>(
                    self.isolate
                        .factory()
                        .new_string_from_one_byte(
                            one_byte_vector_with_length(self.one_byte_ptr.cast(), self.current_index),
                            AllocationType::Young,
                        )
                        .to_handle_checked(),
                );
            } else {
                return MaybeDirectHandle::from_maybe_handle_2(self.isolate.factory().new_string_from_two_byte(
                    Vector::with_data(self.two_byte_ptr, self.current_index),
                    AllocationType::Young,
                ));
            }
        }
        rt::dcheck!(matches!(result, JsonStringifierResult::EXCEPTION));
        check!(self.isolate.has_exception(), c"isolate_->has_exception()");
        MaybeDirectHandle::new()
    }

    pub unsafe fn initialize_replacer(&self, replacer: Handle<JSAny>) -> bool {
        rt::dcheck!(self.property_list.base.is_null());
        rt::dcheck!(self.replacer_function.base.is_null());
        let is_array = Object::is_array(DirectHandle::from_handle_js_any(replacer));
        if is_array.is_nothing() {
            return false;
        }
        if is_array.from_just() {
            rt::scoped!(HandleScope, handle_scope = HandleScope::new(self.isolate));
            let mut set = self.factory().new_ordered_hash_set();
            let mut length_obj = DirectHandle::<Object, Handle<Object>>::new();
            if !Object::get_length_from_array_like(
                self.isolate,
                DirectHandle::from_handle(cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(replacer)),
            )
            .to_direct_handle_ptr(length_obj.p())
            {
                rt::dcheck!(self.isolate.has_exception());
                return false;
            }
            let mut length: u32 = 0;
            if !Object::to_uint32(length_obj.deref_object(), length.p()) {
                length = MAX_UINT32;
            }
            let mut i: u32 = 0;
            while i < length {
                'next: {
                    let mut element = Handle::<Object>::new();
                    let mut key = Handle_2::<String>::new();
                    if !Object::get_element(self.isolate, DirectHandle::from_handle(replacer), i).to_2(element.p()) {
                        rt::dcheck!(self.isolate.has_exception());
                        return false;
                    }
                    if is_number(element.deref_object()) || is_string(element.deref_object()) {
                        if !Object::to_string_object_handle(self.isolate, element).to(key.p()) {
                            return false;
                        }
                    } else if is_js_primitive_wrapper(element.deref_object()) {
                        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                            cast::<JSPrimitiveWrapper, Object, _, Handle_2<JSPrimitiveWrapper>>(element).value().base,
                            self.isolate,
                        );
                        if is_number(value.deref_object()) || is_string(value.deref_object()) {
                            if !Object::to_string_object_handle(self.isolate, element).to(key.p()) {
                                return false;
                            }
                        }
                    }
                    if key.base.is_null() {
                        break 'next;
                    }
                    // Object keys are internalized, so do it here.
                    key = self.factory().internalize_string_string(key);
                    let set_candidate =
                        OrderedHashSet::add_handle(self.isolate, set, DirectHandle::from_handle_string(key));
                    if !set_candidate.to_handle(set.p()) {
                        check!(self.isolate.has_exception(), c"isolate_->has_exception()");
                        return false;
                    }
                }
                i += 1;
            }
            self.m().property_list =
                OrderedHashSet::convert_to_keys_array(self.isolate, set, GetKeysConversion::KeepNumbers);
            self.m().property_list = handle_scope.close_and_escape(self.property_list);
        } else if is_callable(replacer.deref().base) {
            self.m().replacer_function = cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(replacer);
        }
        true
    }

    pub unsafe fn initialize_gap(&self, mut gap: Handle<Object>) -> bool {
        rt::dcheck!(self.gap.is_null());
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        if is_js_primitive_wrapper(gap.deref_object()) {
            let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                cast::<JSPrimitiveWrapper, Object, _, Handle_2<JSPrimitiveWrapper>>(gap).value().base,
                self.isolate,
            );
            if is_string(value.deref_object()) {
                if !Object::to_string_object_handle(self.isolate, gap).to_3::<_, Handle_2<String>>(gap.p()) {
                    return false;
                }
            } else if is_number(value.deref_object()) {
                if !Object::to_number_object_handle(self.isolate, gap).to_3::<_, Handle<Number>>(gap.p()) {
                    return false;
                }
            }
        }
        if is_string(gap.deref_object()) {
            let gap_string = cast::<String, Object, _, Handle_2<String>>(gap);
            if gap_string.length() > 0 {
                let gap_length = gap_string.length().min(10);
                self.m().gap = new_array::<u16>(gap_length.wrapping_add(1) as usize);
                String::write_to_flat(gap_string.deref(), self.gap, 0, gap_length);
                for i in 0..gap_length {
                    if *self.gap.offset(i as isize) as i32 > String::MAX_ONE_BYTE_CHAR_CODE {
                        self.change_encoding();
                        break;
                    }
                }
                *self.gap.offset(gap_length as isize).m() = 0;
            }
        } else if is_number(gap.deref_object()) {
            let value: f64 = rt::min(Object::number_value_object(gap.deref_object()), 10.0f64);
            if value > 0.0 {
                let gap_length = double_to_uint32(value);
                self.m().gap = new_array::<u16>(gap_length.wrapping_add(1) as usize);
                for i in 0..gap_length {
                    *self.gap.offset(i as isize).m() = b' ' as u16;
                }
                *self.gap.offset(gap_length as isize).m() = 0;
            }
        }
        true
    }

    pub unsafe fn apply_to_json_function(
        &self,
        mut object: Handle<JSAny>,
        mut key: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeHandle<JSAny> {
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate));
        // Retrieve toJSON function. The LookupIterator automatically handles
        // the ToObject() equivalent ("GetRoot") if {object} is a BigInt.
        let mut fun = DirectHandle::<Object, Handle<Object>>::new();
        rt::local!(
            it = LookupIterator::construct(
                self.isolate,
                DirectHandle::from_handle(object),
                DirectHandle::from_handle_internalized_string(self.factory().to_json_string()),
                LookupIteratorConfiguration::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR
            )
        );
        if !Object::get_property(it, false).to_direct_handle(fun.p()) {
            rt::dcheck!(self.isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_callable(fun.deref_object()) {
            return MaybeHandle::from_handle_2(object);
        }
        // Call toJSON function.
        if is_smi_object(key.deref_object()) {
            key = DirectHandle::<Object, Handle<Object>>::from_handle_string(
                self.factory().smi_to_string(cast::<Smi, Object, _, _>(key.deref_object()), NumberCacheMode::Both),
            );
        }
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] = [key];
        if !cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Execution::call(
            self.isolate,
            fun,
            DirectHandle::from_handle_js_any(object),
            vector_of_2(args.p()).to_vector(),
        ))
        .to_2(object.p())
        {
            rt::dcheck!(self.isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle_2(scope.close_and_escape_handle(object))
    }

    pub unsafe fn apply_replacer_function(
        &self,
        mut value: Handle<JSAny>,
        mut key: DirectHandle<Object, Handle<Object>>,
        initial_holder: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeHandle<JSAny> {
        rt::scoped!(HandleScope, scope = HandleScope::new(self.isolate));
        if is_smi_object(key.deref_object()) {
            key = DirectHandle::<Object, Handle<Object>>::from_handle_string(
                self.factory().smi_to_string(cast::<Smi, Object, _, _>(key.deref_object()), NumberCacheMode::Both),
            );
        }
        let mut args: [DirectHandle<Object, Handle<Object>>; 2] =
            [key, DirectHandle::<Object, Handle<Object>>::from_handle_js_any(value)];
        let holder = self.current_holder(DirectHandle::from_handle_js_any(value), initial_holder);
        if !cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_receiver(self.replacer_function),
            DirectHandle::from_direct_handle_js_receiver(holder),
            vector_of_2(args.p()).to_vector(),
        ))
        .to_2(value.p())
        {
            rt::dcheck!(self.isolate.has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle_2(scope.close_and_escape_handle(value))
    }

    pub unsafe fn current_holder(
        &self,
        value: DirectHandle<Object, Handle<Object>>,
        initial_holder: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<JSReceiver> {
        if self.stack.empty() {
            let holder = <DirectHandle<JSObject>>::from_handle(self.factory().new_js_object(
                DirectHandle::from_handle(self.isolate.object_function()),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::add_property(
                self.isolate,
                holder,
                DirectHandle::from_handle_internalized_string(self.factory().empty_string()),
                initial_holder,
                NONE,
            );
            <DirectHandle<JSReceiver>>::from_direct_handle_js_object(holder)
        } else {
            <DirectHandle<JSReceiver>>::with_object(
                cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(self.stack.back_mut().second.deref_object()),
                self.isolate,
            )
        }
    }

    pub unsafe fn stack_push(&self, object: Handle<Object>, key: Handle<Object>) -> JsonStringifierResult {
        if !self.need_stack {
            self.m().stack_nesting_level = self.stack_nesting_level.wrapping_add(1);
            if self.stack_nesting_level > 10 {
                self.m().need_stack = true;
                return JsonStringifierResult::NEED_STACK;
            }
            return JsonStringifierResult::SUCCESS;
        }
        let check = StackLimitCheck::new(self.isolate);
        if check.has_overflowed() {
            self.isolate.stack_overflow();
            return JsonStringifierResult::EXCEPTION;
        }
        let raw_obj = object.deref_object();
        let size = self.stack.size();
        for i in 0..size {
            if self.stack.index_mut(i).second.deref_object().eq(raw_obj.base) {
                let circle_description =
                    self.construct_circular_structure_error_message(DirectHandle::from_handle(key), i);
                let error = DirectHandle::<Object, Handle<Object>>::from_handle_js_object(
                    self.factory()
                        .new_type_error_with_args_string_handle(MessageTemplate::CircularStructure, circle_description),
                );
                self.isolate.throw(error.deref_object(), Ptr::null(), false);
                return JsonStringifierResult::EXCEPTION;
            }
        }
        self.stack.emplace_back_with_2_args::<Ptr<Handle<Object>>, Ptr<Handle<Object>>, _, _>(key, object);
        JsonStringifierResult::SUCCESS
    }

    pub unsafe fn stack_pop(&self) {
        if !self.need_stack {
            self.m().stack_nesting_level = self.stack_nesting_level.wrapping_sub(1);
            return;
        }
        self.stack.pop_back();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularStructureMessageBuilder {
    pub builder: IncrementalStringBuilder,
}

impl CircularStructureMessageBuilder {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) { self.builder.construct(isolate); }

    #[inline]
    pub unsafe fn append_start_line(&self, start_object: DirectHandle<Object, Handle<Object>>) {
        self.builder.append_c_string(*START_PREFIX.p());
        self.builder
            .append_c_string_literal::<37, 37>(Ptr::new(rt::literal(b"starting at object with constructor \0")));
        self.append_constructor_name(start_object);
    }

    #[inline]
    pub unsafe fn append_normal_line(
        &self,
        key: DirectHandle<Object, Handle<Object>>,
        object: DirectHandle<Object, Handle<Object>>,
    ) {
        self.builder.append_c_string(*LINE_PREFIX.p());
        self.append_key(key);
        self.builder.append_c_string_literal::<29, 29>(Ptr::new(rt::literal(b" -> object with constructor \0")));
        self.append_constructor_name(object);
    }

    #[inline]
    pub unsafe fn append_closing_line(&self, closing_key: DirectHandle<Object, Handle<Object>>) {
        self.builder.append_c_string(*END_PREFIX.p());
        self.append_key(closing_key);
        self.builder.append_c_string_literal::<19, 19>(Ptr::new(rt::literal(b" closes the circle\0")));
    }

    #[inline]
    pub unsafe fn append_ellipsis(&self) {
        self.builder.append_c_string(*LINE_PREFIX.p());
        self.builder.append_c_string_literal::<4, 4>(Ptr::new(rt::literal(b"...\0")));
    }

    #[inline]
    pub unsafe fn finish(&self) -> MaybeDirectHandle<String> { self.builder.finish(ShouldThrow::ThrowOnError) }

    #[inline]
    pub unsafe fn append_constructor_name(&self, object: DirectHandle<Object, Handle<Object>>) {
        self.builder.append_character(39);
        let constructor_name =
            JSReceiver::get_constructor_name(self.builder.isolate(), cast::<JSReceiver, Object, _, _>(object));
        self.builder.append_string_string(constructor_name);
        self.builder.append_character(39);
    }

    /// A key can either be a string, the empty string or a Smi.
    #[inline]
    pub unsafe fn append_key(&self, key: DirectHandle<Object, Handle<Object>>) {
        if is_smi_object(key.deref_object()) {
            self.builder.append_c_string_literal::<7, 7>(Ptr::new(rt::literal(b"index \0")));
            self.append_smi(cast::<Smi, Object, _, _>(key.deref_object()));
            return;
        }
        check!(is_string(key.deref_object()), c"IsString(*key)");
        let key_as_string = cast::<String, Object, _, DirectHandle<String>>(key);
        if key_as_string.length() == 0 {
            self.builder.append_c_string_literal::<12, 12>(Ptr::new(rt::literal(b"<anonymous>\0")));
        } else {
            self.builder.append_c_string_literal::<11, 11>(Ptr::new(rt::literal(b"property '\0")));
            self.builder.append_string_string(key_as_string);
            self.builder.append_character(39);
        }
    }

    #[inline]
    pub unsafe fn append_smi(&self, smi: TaggedSmi) {
        const { assert!(Smi::MAX_VALUE <= i32::MAX) };
        const { assert!(Smi::MIN_VALUE as isize >= -2147483648) };
        // sizeof(string) includes \0.
        rt::local!(chars, [i8; 11]);
        let buffer = Vector::<i8>::with_data(chars.cast(), BUFFER_SIZE as usize);
        self.builder.append_string(int_to_string_view(smi.value(), buffer));
    }
}

/// sizeof(string) includes \0.
pub const BUFFER_SIZE: u32 = (c"-2147483648".to_bytes_with_nul().len() - 1) as u32;

pub static START_PREFIX: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"\n    --> ".as_ptr()));

pub static END_PREFIX: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"\n    --- ".as_ptr()));

pub static LINE_PREFIX: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"\n    |     ".as_ptr()));

impl JsonStringifier {
    /// Uses the current stack to provide a detailed error message of
    /// the objects involved in the circular structure.
    pub unsafe fn construct_circular_structure_error_message(
        &self,
        last_key: DirectHandle<Object, Handle<Object>>,
        start_index: usize,
    ) -> Handle_2<String> {
        // DCHECK(start_index < stack.size());
        rt::local!(builder = CircularStructureMessageBuilder::construct(self.isolate));
        // We track the index to be printed next for better readability.
        let mut index = start_index;
        let stack_size = self.stack.size();
        builder.append_start_line(DirectHandle::from_handle(
            self.stack
                .index_mut({
                    let v = index;
                    index = v.wrapping_add(1);
                    v
                })
                .second,
        ));
        // Append a maximum of CIRCULAR_ERROR_MESSAGE_PREFIX_COUNT normal lines.
        let prefix_end = stack_size.min(index.wrapping_add(Self::CIRCULAR_ERROR_MESSAGE_PREFIX_COUNT as usize));
        while index < prefix_end {
            builder.append_normal_line(
                DirectHandle::from_handle(self.stack.index_mut(index).first),
                DirectHandle::from_handle(self.stack.index_mut(index).second),
            );
            index = index.wrapping_add(1);
        }
        // If the circle consists of too many objects, we skip them and just
        // print an ellipsis.
        if stack_size > index.wrapping_add(Self::CIRCULAR_ERROR_MESSAGE_POSTFIX_COUNT as usize) {
            builder.append_ellipsis();
        }
        // Since we calculate the postfix lines from the back of the stack,
        // we have to ensure that lines are not printed twice.
        index = index.max(stack_size.wrapping_sub(Self::CIRCULAR_ERROR_MESSAGE_POSTFIX_COUNT as usize));
        while index < stack_size {
            builder.append_normal_line(
                DirectHandle::from_handle(self.stack.index_mut(index).first),
                DirectHandle::from_handle(self.stack.index_mut(index).second),
            );
            index = index.wrapping_add(1);
        }
        builder.append_closing_line(last_key);
        let mut result = Handle_2::<String>::new();
        if !indirect_handle(builder.finish(), self.isolate).to(result.p()) {
            return Handle_2::<String>::from_handle(self.factory().empty_string());
        }
        result
    }
}

pub unsafe fn may_have_interesting_properties(isolate: Ptr<Isolate>, object: Tagged<JSReceiver>) -> bool {
    {
        rt::local!(
            iter = PrototypeIterator::construct_tagged(
                isolate,
                object,
                WhereToStart::StartAtReceiver,
                WhereToEnd::END_AT_NULL
            )
        );
        while !iter.is_at_end() {
            if iter.get_current::<JSPrototype, TaggedUnion<JSPrototype>>().base.map().may_have_interesting_properties()
            {
                return true;
            }
            iter.advance();
        }
    }
    false
}

impl JsonStringifier {
    pub unsafe fn serialize__no_deferred_string_key(
        &self,
        mut object: Handle<JSAny>,
        comma: bool,
        key: Handle<Object>,
    ) -> JsonStringifierResult {
        let interrupt_check = StackLimitCheck::new(self.isolate);
        if interrupt_check.interrupt_requested(InterruptLevel::AnyEffect)
            && is_exception_hole_object(self.isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect))
        {
            return JsonStringifierResult::EXCEPTION;
        }
        let initial_value = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(object);
        if !is_smi_object(object.deref().base) {
            let instance_type = cast::<HeapObject, JSAny, _, TaggedHeapObject>(object.deref()).map().instance_type();
            if (is_js_receiver(instance_type)
                && may_have_interesting_properties(self.isolate, cast::<JSReceiver, JSAny, _, _>(object.deref())))
                || is_bigint(instance_type)
            {
                if !self.need_stack && self.stack_nesting_level > 0 {
                    self.m().need_stack = true;
                    return JsonStringifierResult::NEED_STACK;
                }
                self.m().need_stack = true;
                if !self.apply_to_json_function(object, DirectHandle::from_handle(key)).to_2(object.p()) {
                    // DCHECK((isolate)->has_exception());
                    return JsonStringifierResult::EXCEPTION;
                }
            }
        }
        if !self.replacer_function.base.is_null() {
            self.m().need_stack = true;
            if !self
                .apply_replacer_function(
                    object,
                    DirectHandle::from_handle(key),
                    DirectHandle::from_direct_handle_js_any(initial_value),
                )
                .to_2(object.p())
            {
                // DCHECK((isolate)->has_exception());
                return JsonStringifierResult::EXCEPTION;
            }
        }
        if is_smi_object(object.deref().base) {
            return self.serialize_smi(cast::<Smi, JSAny, _, _>(object.deref()));
        }
        let instance_type = cast::<HeapObject, JSAny, _, TaggedHeapObject>(object.deref()).map().instance_type();
        match instance_type {
            instance_types::HEAP_NUMBER_TYPE => {
                self.serialize_heap_number(DirectHandle::from_handle(
                    cast::<HeapNumber, JSAny, _, Handle_2<HeapNumber>>(object),
                ))
            }
            instance_types::BIGINT_TYPE => {
                self.isolate.throw(
                    TaggedObject::from_tagged_impl(
                        self.factory().new_type_error(MessageTemplate::BigIntSerializeJSON).deref().base.base,
                    ),
                    Ptr::null(),
                    false,
                );
                JsonStringifierResult::EXCEPTION
            }
            instance_types::ODDBALL_TYPE => match cast::<Oddball, JSAny, _, Tagged<Oddball>>(object.deref()).kind() {
                Oddball::FALSE => {
                    self.append_c_string_literal::<6>(Ptr::new(rt::literal(b"false\0")));
                    JsonStringifierResult::SUCCESS
                }
                Oddball::TRUE => {
                    self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"true\0")));
                    JsonStringifierResult::SUCCESS
                }
                Oddball::NULL => {
                    self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                    JsonStringifierResult::SUCCESS
                }
                _ => JsonStringifierResult::UNCHANGED,
            },
            instance_types::JS_ARRAY_TYPE => self.serialize_js_array(cast::<JSArray, JSAny, _, _>(object), key),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                if !self.need_stack {
                    self.m().need_stack = true;
                    return JsonStringifierResult::NEED_STACK;
                }
                self.serialize_js_primitive_wrapper(cast::<JSPrimitiveWrapper, JSAny, _, _>(object), key)
            }
            instance_types::SYMBOL_TYPE => JsonStringifierResult::UNCHANGED,
            instance_types::JS_RAW_JSON_TYPE => {
                let raw_json_obj =
                    <DirectHandle<JSRawJson>>::from_handle(cast::<JSRawJson, JSAny, _, Handle_2<JSRawJson>>(object));
                let raw_json: Handle_2<String> = if raw_json_obj.has_initial_layout(self.isolate) {
                    // Fast path: the object returned by JSON.rawJSON has its initial map
                    // intact.
                    cast::<String, Object, _, Handle_2<String>>(handle::<_, Handle<Object>>(
                        raw_json_obj.in_object_property_at_offset(size_of::<JSRawJson>() as i32),
                        self.isolate,
                    ))
                } else {
                    // Slow path: perform a property get for "rawJSON". Because raw JSON
                    // objects are created frozen, it is still guaranteed that there will
                    // be a property named "rawJSON" that is a String. Their initial maps
                    // only change due to VM-internal operations like being optimized for
                    // being used as a prototype.
                    cast::<String, Object, _, Handle_2<String>>(
                        JSReceiver::get_property(
                            self.isolate,
                            <DirectHandle<JSReceiver>>::from_direct_handle_js_raw_json(raw_json_obj),
                            DirectHandle::from_handle_internalized_string(self.isolate.factory().raw_json_string()),
                        )
                        .to_handle_checked_2(),
                    )
                };
                self.append_string_string(raw_json);
                JsonStringifierResult::SUCCESS
            }
            instance_types::HOLE_TYPE => unreachable!(),
            instance_types::WASM_STRUCT_TYPE
            | instance_types::WASM_CUSTOM_MAP_TYPE
            | instance_types::WASM_ARRAY_TYPE => JsonStringifierResult::UNCHANGED,
            _ => {
                if instance_type::is_string(instance_type) {
                    self.serialize_string::<false>(cast::<String, JSAny, _, _>(object));
                    JsonStringifierResult::SUCCESS
                } else {
                    // Make sure that we have a JSReceiver before we cast it to one.
                    // If we ever leak an internal object that is not a JSReceiver it could
                    // end up here and lead to a type confusion.
                    check!(heap_object::is_js_receiver(object.deref().base), c"IsJSReceiver(*object)");
                    if is_callable_heap_object(cast::<HeapObject, JSAny, _, _>(object.deref())) {
                        return JsonStringifierResult::UNCHANGED;
                    }
                    // Go to slow path for global proxy and objects requiring access checks.
                    if is_js_proxy(instance_type) {
                        return self.serialize_js_proxy(cast::<JSProxy, JSAny, _, _>(object), key);
                    }
                    // WASM_{STRUCT,ARRAY}_TYPE are handled in `case:` blocks above.
                    // DCHECK(is_js_object(*object));
                    self.serialize_js_object(cast::<JSObject, JSAny, _, _>(object), key)
                }
            }
        }
    }

    pub unsafe fn serialize__deferred_string_key(
        &self,
        mut object: Handle<JSAny>,
        comma: bool,
        key: Handle<Object>,
    ) -> JsonStringifierResult {
        let interrupt_check = StackLimitCheck::new(self.isolate);
        if interrupt_check.interrupt_requested(InterruptLevel::AnyEffect)
            && is_exception_hole_object(self.isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect))
        {
            return JsonStringifierResult::EXCEPTION;
        }
        let initial_value = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(object);
        if !is_smi_object(object.deref().base) {
            let instance_type = cast::<HeapObject, JSAny, _, TaggedHeapObject>(object.deref()).map().instance_type();
            if (is_js_receiver(instance_type)
                && may_have_interesting_properties(self.isolate, cast::<JSReceiver, JSAny, _, _>(object.deref())))
                || is_bigint(instance_type)
            {
                if !self.need_stack && self.stack_nesting_level > 0 {
                    self.m().need_stack = true;
                    return JsonStringifierResult::NEED_STACK;
                }
                self.m().need_stack = true;
                if !self.apply_to_json_function(object, DirectHandle::from_handle(key)).to_2(object.p()) {
                    // DCHECK((isolate)->has_exception());
                    return JsonStringifierResult::EXCEPTION;
                }
            }
        }
        if !self.replacer_function.base.is_null() {
            self.m().need_stack = true;
            if !self
                .apply_replacer_function(
                    object,
                    DirectHandle::from_handle(key),
                    DirectHandle::from_direct_handle_js_any(initial_value),
                )
                .to_2(object.p())
            {
                // DCHECK((isolate)->has_exception());
                return JsonStringifierResult::EXCEPTION;
            }
        }
        if is_smi_object(object.deref().base) {
            self.serialize_deferred_key(comma, key);
            return self.serialize_smi(cast::<Smi, JSAny, _, _>(object.deref()));
        }
        let instance_type = cast::<HeapObject, JSAny, _, TaggedHeapObject>(object.deref()).map().instance_type();
        match instance_type {
            instance_types::HEAP_NUMBER_TYPE => {
                self.serialize_deferred_key(comma, key);
                self.serialize_heap_number(DirectHandle::from_handle(
                    cast::<HeapNumber, JSAny, _, Handle_2<HeapNumber>>(object),
                ))
            }
            instance_types::BIGINT_TYPE => {
                self.isolate.throw(
                    TaggedObject::from_tagged_impl(
                        self.factory().new_type_error(MessageTemplate::BigIntSerializeJSON).deref().base.base,
                    ),
                    Ptr::null(),
                    false,
                );
                JsonStringifierResult::EXCEPTION
            }
            instance_types::ODDBALL_TYPE => match cast::<Oddball, JSAny, _, Tagged<Oddball>>(object.deref()).kind() {
                Oddball::FALSE => {
                    self.serialize_deferred_key(comma, key);
                    self.append_c_string_literal::<6>(Ptr::new(rt::literal(b"false\0")));
                    JsonStringifierResult::SUCCESS
                }
                Oddball::TRUE => {
                    self.serialize_deferred_key(comma, key);
                    self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"true\0")));
                    JsonStringifierResult::SUCCESS
                }
                Oddball::NULL => {
                    self.serialize_deferred_key(comma, key);
                    self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                    JsonStringifierResult::SUCCESS
                }
                _ => JsonStringifierResult::UNCHANGED,
            },
            instance_types::JS_ARRAY_TYPE => {
                self.serialize_deferred_key(comma, key);
                self.serialize_js_array(cast::<JSArray, JSAny, _, _>(object), key)
            }
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                if !self.need_stack {
                    self.m().need_stack = true;
                    return JsonStringifierResult::NEED_STACK;
                }
                self.serialize_deferred_key(comma, key);
                self.serialize_js_primitive_wrapper(cast::<JSPrimitiveWrapper, JSAny, _, _>(object), key)
            }
            instance_types::SYMBOL_TYPE => JsonStringifierResult::UNCHANGED,
            instance_types::JS_RAW_JSON_TYPE => {
                self.serialize_deferred_key(comma, key);
                let raw_json_obj =
                    <DirectHandle<JSRawJson>>::from_handle(cast::<JSRawJson, JSAny, _, Handle_2<JSRawJson>>(object));
                let raw_json: Handle_2<String> = if raw_json_obj.has_initial_layout(self.isolate) {
                    // Fast path: the object returned by JSON.rawJSON has its initial map
                    // intact.
                    cast::<String, Object, _, Handle_2<String>>(handle::<_, Handle<Object>>(
                        raw_json_obj.in_object_property_at_offset(size_of::<JSRawJson>() as i32),
                        self.isolate,
                    ))
                } else {
                    // Slow path: perform a property get for "rawJSON". Because raw JSON
                    // objects are created frozen, it is still guaranteed that there will
                    // be a property named "rawJSON" that is a String. Their initial maps
                    // only change due to VM-internal operations like being optimized for
                    // being used as a prototype.
                    cast::<String, Object, _, Handle_2<String>>(
                        JSReceiver::get_property(
                            self.isolate,
                            <DirectHandle<JSReceiver>>::from_direct_handle_js_raw_json(raw_json_obj),
                            DirectHandle::from_handle_internalized_string(self.isolate.factory().raw_json_string()),
                        )
                        .to_handle_checked_2(),
                    )
                };
                self.append_string_string(raw_json);
                JsonStringifierResult::SUCCESS
            }
            instance_types::HOLE_TYPE => unreachable!(),
            instance_types::WASM_STRUCT_TYPE
            | instance_types::WASM_CUSTOM_MAP_TYPE
            | instance_types::WASM_ARRAY_TYPE => JsonStringifierResult::UNCHANGED,
            _ => {
                if instance_type::is_string(instance_type) {
                    self.serialize_deferred_key(comma, key);
                    self.serialize_string::<false>(cast::<String, JSAny, _, _>(object));
                    JsonStringifierResult::SUCCESS
                } else {
                    // Make sure that we have a JSReceiver before we cast it to one.
                    // If we ever leak an internal object that is not a JSReceiver it could
                    // end up here and lead to a type confusion.
                    check!(heap_object::is_js_receiver(object.deref().base), c"IsJSReceiver(*object)");
                    if is_callable_heap_object(cast::<HeapObject, JSAny, _, _>(object.deref())) {
                        return JsonStringifierResult::UNCHANGED;
                    }
                    // Go to slow path for global proxy and objects requiring access checks.
                    self.serialize_deferred_key(comma, key);
                    if is_js_proxy(instance_type) {
                        return self.serialize_js_proxy(cast::<JSProxy, JSAny, _, _>(object), key);
                    }
                    // WASM_{STRUCT,ARRAY}_TYPE are handled in `case:` blocks above.
                    // DCHECK(is_js_object(*object));
                    self.serialize_js_object(cast::<JSObject, JSAny, _, _>(object), key)
                }
            }
        }
    }

    pub unsafe fn serialize_js_primitive_wrapper(
        &self,
        object: Handle_2<JSPrimitiveWrapper>,
        key: Handle<Object>,
    ) -> JsonStringifierResult {
        let raw = object.value().base;
        if is_string(raw) {
            let mut value = Handle::<Object>::new();
            if !Object::to_string(self.isolate, object).to_3::<_, Handle_2<String>>(value.p()) {
                return JsonStringifierResult::EXCEPTION;
            }
            self.serialize_string::<false>(cast::<String, Object, _, _>(value));
        } else if is_number(raw) {
            let mut value = DirectHandle::<Object, Handle<Object>>::new();
            if !Object::to_number_js_primitive_wrapper(self.isolate, object).to_direct_handle_number(value.p()) {
                rt::dcheck!(self.isolate.has_exception());
                return JsonStringifierResult::EXCEPTION;
            }
            if is_smi_object(value.deref_object()) {
                return self.serialize_smi(cast::<Smi, Object, _, _>(value.deref_object()));
            }
            self.serialize_heap_number(cast::<HeapNumber, Object, _, _>(value));
        } else if heap_object::is_bigint(raw) {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.factory().new_type_error(MessageTemplate::BigIntSerializeJSON).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return JsonStringifierResult::EXCEPTION;
        } else if is_boolean(raw) {
            if is_true_object(raw) {
                self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"true\0")));
            } else {
                self.append_c_string_literal::<6>(Ptr::new(rt::literal(b"false\0")));
            }
        } else {
            // ES6 24.3.2.1 step 10.c, serialize as an ordinary JSObject.
            return self.serialize_js_object(Handle_2::from_handle(object), key);
        }
        JsonStringifierResult::SUCCESS
    }

    pub unsafe fn serialize_smi(&self, object: TaggedSmi) -> JsonStringifierResult {
        const { assert!(Smi::MAX_VALUE <= i32::MAX) };
        const { assert!(Smi::MIN_VALUE as isize >= -2147483648) };
        // sizeof(string) includes \0.
        rt::local!(chars, [i8; 11]);
        let buffer = Vector::<i8>::with_data(chars.cast(), SERIALIZE_SMI_BUFFER_SIZE as usize);
        self.append_string(int_to_string_view(object.value(), buffer));
        JsonStringifierResult::SUCCESS
    }
}

/// sizeof(string) includes \0.
pub const SERIALIZE_SMI_BUFFER_SIZE: u32 = (c"-2147483648".to_bytes_with_nul().len() - 1) as u32;

impl JsonStringifier {
    pub unsafe fn serialize_double(&self, number: f64) -> JsonStringifierResult {
        if isinf_f64(number) || isnan_f64(number) {
            self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
            return JsonStringifierResult::SUCCESS;
        }
        rt::local!(chars, [i8; 100]);
        let buffer = Vector::<i8>::with_data(chars.cast(), SERIALIZE_DOUBLE_BUFFER_SIZE as usize);
        let str_ = double_to_string_view(number, buffer);
        self.append_string(str_);
        JsonStringifierResult::SUCCESS
    }
}

pub const SERIALIZE_DOUBLE_BUFFER_SIZE: u32 = 100;

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn serialize_js_array(&self, object: Handle_2<JSArray>, key: Handle<Object>) -> JsonStringifierResult {
        let mut length: u32 = 0;
        check!(
            Object::to_array_length(object.length().base, length.p()),
            c"Object::ToArrayLength(object->length(), &length)"
        );
        // DCHECK(!is_access_check_needed(*object));
        if length == 0 {
            self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"[]\0")));
            return JsonStringifierResult::SUCCESS;
        }
        let stack_push = self.stack_push(Handle::from_handle(object), key);
        if !matches!(stack_push, JsonStringifierResult::SUCCESS) {
            return stack_push;
        }
        self.append_character(b'[');
        self.indent();
        let mut slow_path_index: u32 = 0;
        let mut result = JsonStringifierResult::UNCHANGED;
        if self.replacer_function.base.is_null() {
            match object.get_elements_kind() {
                ElementsKind::PACKED_SMI_ELEMENTS => {
                    result = self.serialize_fixed_array_with_interrupt_check_2::<{ ElementsKind::PACKED_SMI_ELEMENTS as u8 }, FixedArray>(DirectHandle::from_handle(object), length, slow_path_index.p());
                }
                ElementsKind::HOLEY_SMI_ELEMENTS => {
                    result = self.serialize_fixed_array_with_interrupt_check::<{ ElementsKind::HOLEY_SMI_ELEMENTS as u8 }, FixedArray>(DirectHandle::from_handle(object), length, slow_path_index.p());
                }
                ElementsKind::PACKED_ELEMENTS => {
                    result = self.serialize_fixed_array_with_possible_transitions_packed_elements(
                        DirectHandle::from_handle(object),
                        length,
                        slow_path_index.p(),
                    );
                }
                ElementsKind::HOLEY_ELEMENTS => {
                    result = self.serialize_fixed_array_with_possible_transitions_holey_elements(
                        DirectHandle::from_handle(object),
                        length,
                        slow_path_index.p(),
                    );
                }
                ElementsKind::PACKED_DOUBLE_ELEMENTS => {
                    result = self.serialize_fixed_array_with_interrupt_check_2::<{ ElementsKind::PACKED_DOUBLE_ELEMENTS as u8 }, FixedDoubleArray>(DirectHandle::from_handle(object), length, slow_path_index.p());
                }
                ElementsKind::HOLEY_DOUBLE_ELEMENTS => {
                    result = self.serialize_fixed_array_with_interrupt_check::<{ ElementsKind::HOLEY_DOUBLE_ELEMENTS as u8 }, FixedDoubleArray>(DirectHandle::from_handle(object), length, slow_path_index.p());
                }
                _ => {}
            }
        }
        if matches!(result, JsonStringifierResult::UNCHANGED) {
            // Slow path for non-fast elements and fall-back in edge cases.
            result =
                self.serialize_array_like_slow(DirectHandle::from_handle_js_array(object), slow_path_index, length);
        }
        if !matches!(result, JsonStringifierResult::SUCCESS) {
            return result;
        }
        self.unindent();
        self.new_line();
        self.append_character(b']');
        self.stack_pop();
        JsonStringifierResult::SUCCESS
    }
}

pub trait SerializeFixedArrayElement<T, const KIND: u8>: Sized {
    unsafe fn serialize_fixed_array_element(
        &self,
        elements: Tagged<T>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult;
}

pub trait SerializeFixedArrayElement_2<T, const KIND: u8>: Sized {
    unsafe fn serialize_fixed_array_element(
        &self,
        elements: Tagged<T>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult;
}

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn serialize_fixed_array_with_possible_transitions_holey_elements(
        &self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: Ptr<u32>,
    ) -> JsonStringifierResult {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        let old_length = DirectHandle::<Object, Handle<Object>>::with_object_object(array.length().base, self.isolate);
        let is_holey = true;
        let mut should_check_treat_hole_as_undefined = true;
        for i in 0..length {
            if array.length().ne(old_length.deref_object().base)
                || !matches!(array.get_elements_kind(), ElementsKind::HOLEY_ELEMENTS)
            {
                // Array was modified during serialize_element.
                *slow_path_index.m() = i;
                return JsonStringifierResult::UNCHANGED;
            }
            let current_element = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements()).get(i);
            if is_holey && is_the_hole_object(current_element) {
                if should_check_treat_hole_as_undefined {
                    if !can_fast_serialize_js_array(self.isolate, array.deref()) {
                        *slow_path_index.m() = i;
                        return JsonStringifierResult::UNCHANGED;
                    }
                    should_check_treat_hole_as_undefined = false;
                }
                self.separator(i == 0);
                self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
            } else {
                self.separator(i == 0);
                let result = self.serialize_element(
                    self.isolate,
                    handle(cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(current_element), self.isolate),
                    i as i32,
                );
                if matches!(result, JsonStringifierResult::UNCHANGED) {
                    self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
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
        &self,
        array: DirectHandle<JSArray>,
        length: u32,
        slow_path_index: Ptr<u32>,
    ) -> JsonStringifierResult {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        let old_length = DirectHandle::<Object, Handle<Object>>::with_object_object(array.length().base, self.isolate);
        let is_holey = false;
        let mut should_check_treat_hole_as_undefined = true;
        for i in 0..length {
            if array.length().ne(old_length.deref_object().base)
                || !matches!(array.get_elements_kind(), ElementsKind::PACKED_ELEMENTS)
            {
                // Array was modified during serialize_element.
                *slow_path_index.m() = i;
                return JsonStringifierResult::UNCHANGED;
            }
            let current_element = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(array.elements()).get(i);
            if is_holey && is_the_hole_object(current_element) {
                if should_check_treat_hole_as_undefined {
                    if !can_fast_serialize_js_array(self.isolate, array.deref()) {
                        *slow_path_index.m() = i;
                        return JsonStringifierResult::UNCHANGED;
                    }
                    should_check_treat_hole_as_undefined = false;
                }
                self.separator(i == 0);
                self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
            } else {
                self.separator(i == 0);
                let result = self.serialize_element(
                    self.isolate,
                    handle(cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(current_element), self.isolate),
                    i as i32,
                );
                if matches!(result, JsonStringifierResult::UNCHANGED) {
                    self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                } else if !matches!(result, JsonStringifierResult::SUCCESS) {
                    return result;
                }
            }
        }
        JsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_holey_double_elements(
        &self,
        elements: Tagged<FixedDoubleArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        if elements.is_the_hole_isolate(self.isolate, i) {
            if bailout_on_hole {
                return JsonStringifierResult::UNCHANGED;
            }
            self.separator(i == 0);
            self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
            return JsonStringifierResult::SUCCESS;
        }
        // DCHECK(!elements->is_the_hole(isolate, i));
        self.separator(i == 0);
        self.serialize_double(elements.get_scalar(i));
        JsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_holey_smi_elements(
        &self,
        elements: Tagged<FixedArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        if elements.is_the_hole(self.isolate, i) {
            if bailout_on_hole {
                return JsonStringifierResult::UNCHANGED;
            }
            self.separator(i == 0);
            self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
            return JsonStringifierResult::SUCCESS;
        }
        // DCHECK(!elements->is_the_hole(isolate, i));
        self.separator(i == 0);
        self.serialize_smi(cast::<Smi, Object, _, _>(elements.get(i)));
        JsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_packed_double_elements(
        &self,
        elements: Tagged<FixedDoubleArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        // DCHECK(!elements->is_the_hole(isolate, i));
        self.separator(i == 0);
        self.serialize_double(elements.get_scalar(i));
        JsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_fixed_array_element_packed_smi_elements(
        &self,
        elements: Tagged<FixedArray>,
        i: u32,
        array: Tagged<JSArray>,
        bailout_on_hole: bool,
    ) -> JsonStringifierResult {
        // DCHECK(!elements->is_the_hole(isolate, i));
        self.separator(i == 0);
        self.serialize_smi(cast::<Smi, Object, _, _>(elements.get(i)));
        JsonStringifierResult::SUCCESS
    }
}

rt::forward!(JsonStringifier as SerializeFixedArrayElement<FixedDoubleArray, { ElementsKind::HOLEY_DOUBLE_ELEMENTS as u8 }>: serialize_fixed_array_element(&self, elements: Tagged<FixedDoubleArray>, i: u32, array: Tagged<JSArray>, bailout_on_hole: bool) -> JsonStringifierResult = Self::serialize_fixed_array_element_holey_double_elements);
rt::forward!(JsonStringifier as SerializeFixedArrayElement<FixedArray, { ElementsKind::HOLEY_SMI_ELEMENTS as u8 }>: serialize_fixed_array_element(&self, elements: Tagged<FixedArray>, i: u32, array: Tagged<JSArray>, bailout_on_hole: bool) -> JsonStringifierResult = Self::serialize_fixed_array_element_holey_smi_elements);
rt::forward!(JsonStringifier as SerializeFixedArrayElement_2<FixedDoubleArray, { ElementsKind::PACKED_DOUBLE_ELEMENTS as u8 }>: serialize_fixed_array_element(&self, elements: Tagged<FixedDoubleArray>, i: u32, array: Tagged<JSArray>, bailout_on_hole: bool) -> JsonStringifierResult = Self::serialize_fixed_array_element_packed_double_elements);
rt::forward!(JsonStringifier as SerializeFixedArrayElement_2<FixedArray, { ElementsKind::PACKED_SMI_ELEMENTS as u8 }>: serialize_fixed_array_element(&self, elements: Tagged<FixedArray>, i: u32, array: Tagged<JSArray>, bailout_on_hole: bool) -> JsonStringifierResult = Self::serialize_fixed_array_element_packed_smi_elements);

impl JsonStringifier {
    pub unsafe fn serialize_array_like_slow(
        &self,
        object: DirectHandle<JSReceiver>,
        start: u32,
        length: u32,
    ) -> JsonStringifierResult {
        if !self.need_stack {
            self.m().need_stack = true;
            return JsonStringifierResult::NEED_STACK;
        }
        // We need to write out at least two characters per array element.
        if length > MAX_SERIALIZABLE_ARRAY_LENGTH {
            self.isolate.throw(
                self.isolate.factory().new_invalid_string_length_error().deref_object(),
                Ptr::null(),
                false,
            );
            return JsonStringifierResult::EXCEPTION;
        }
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        for i in start..length {
            self.separator(i == 0);
            let mut element = Handle::<Object>::new();
            if !JSReceiver::get_element(self.isolate, object, i).to_2(element.p()) {
                rt::dcheck!(self.isolate.has_exception());
                return JsonStringifierResult::EXCEPTION;
            }
            let result = self.serialize_element(self.isolate, cast::<JSAny, Object, _, _>(element), i as i32);
            if matches!(result, JsonStringifierResult::SUCCESS) {
                continue;
            }
            if matches!(result, JsonStringifierResult::UNCHANGED) {
                // Detect overflow sooner for large sparse arrays.
                if self.overflowed {
                    self.isolate.throw(
                        self.isolate.factory().new_invalid_string_length_error().deref_object(),
                        Ptr::null(),
                        false,
                    );
                    return JsonStringifierResult::EXCEPTION;
                }
                self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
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
    pub unsafe fn serialize_js_object(&self, object: Handle_2<JSObject>, key: Handle<Object>) -> JsonStringifierResult {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        if !self.property_list.base.is_null() || !can_fast_serialize_js_object(object.deref(), self.isolate) {
            if !self.need_stack {
                self.m().need_stack = true;
                return JsonStringifierResult::NEED_STACK;
            }
            let stack_push = self.stack_push(Handle::from_handle(object), key);
            if !matches!(stack_push, JsonStringifierResult::SUCCESS) {
                return stack_push;
            }
            let result = self.serialize_js_receiver_slow(DirectHandle::from_handle_js_object(object));
            if !matches!(result, JsonStringifierResult::SUCCESS) {
                return result;
            }
            self.stack_pop();
            return JsonStringifierResult::SUCCESS;
        }
        // DCHECK(!is_js_global_proxy(*object));
        // DCHECK(!object->has_indexed_interceptor());
        // DCHECK(!object->has_named_interceptor());
        let map = <DirectHandle<Map>>::with_object(object.map(), self.isolate);
        if map.number_of_own_descriptors() == 0 {
            self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"{}\0")));
            return JsonStringifierResult::SUCCESS;
        }
        let stack_push = self.stack_push(Handle::from_handle(object), key);
        if !matches!(stack_push, JsonStringifierResult::SUCCESS) {
            return stack_push;
        }
        self.append_character(b'{');
        self.indent();
        let mut comma = false;
        let range = map.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut details = PropertyDetails::empty(PropertyCellType::NO_CELL);
                let descriptors = map.instance_descriptors();
                let name = descriptors.get_key(i);
                // TODO(rossberg): Should this throw?
                if !is_string_heap_object(name.base) {
                    break 'next;
                }
                let key_name =
                    handle::<_, Handle_2<String>>(cast::<String, Name, _, Tagged<String>>(name), self.isolate);
                details = descriptors.get_details(i);
                if details.is_dont_enum() {
                    break 'next;
                }
                let mut property = Handle::<JSAny>::new();
                if matches!(details.location(), PropertyLocation::Field)
                    && map.deref().base.base.eq(object.map().base.base)
                {
                    rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
                    let field_index = FieldIndex::for_details(map.deref(), details);
                    if self.replacer_function.base.is_null() {
                        // If there's no replacer function, read the raw property to avoid
                        // reboxing doubles in mutable boxes.
                        property = handle::<_, Handle<JSAny>>(object.raw_fast_property_at(field_index), self.isolate);
                    } else {
                        // Rebox the value if there is a replacer function since it could change
                        // the value in the box.
                        property = JSObject::fast_property_at(
                            self.isolate,
                            DirectHandle::from_handle(object),
                            details.representation(),
                            field_index,
                        );
                    }
                } else {
                    if !self.need_stack {
                        self.m().need_stack = true;
                        return JsonStringifierResult::NEED_STACK;
                    }
                    if !cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Object::get_property_or_element(
                        self.isolate,
                        DirectHandle::from_handle_js_object(object),
                        DirectHandle::from_handle_string(key_name),
                    ))
                    .to_2(property.p())
                    {
                        rt::dcheck!(self.isolate.has_exception());
                        return JsonStringifierResult::EXCEPTION;
                    }
                }
                // Handle Lazy Closures
                let mut shared = Handle_2::<SharedFunctionInfo>::new();
                if try_cast_js_any::<_, CastTraitsSharedFunctionInfo>(property, shared.p()) {
                    let mut closure_infos = <Tagged<PrototypeSharedClosureInfo>>::new();
                    if map.try_get_prototype_shared_closure_info(closure_infos.p()) {
                        let feedback_cell = <DirectHandle<FeedbackCell>>::with_object(
                            closure_infos.closure_feedback_cell_array().get(shared.feedback_slot() as u32),
                            self.isolate,
                        );
                        rt::local!(
                            t = JSFunctionBuilder::construct(
                                self.isolate,
                                DirectHandle::from_handle(shared),
                                DirectHandle::from_handle(handle::<_, Handle_2<Context>>(
                                    closure_infos.context(),
                                    self.isolate
                                ))
                            )
                        );
                        property = Handle::<JSAny>::from_handle(
                            t.set_feedback_cell(feedback_cell).set_allocation_type(AllocationType::Young).build(),
                        );
                    } else {
                        unreachable!();
                    }
                }
                let result = self.serialize_property(property, comma, key_name);
                if !comma && matches!(result, JsonStringifierResult::SUCCESS) {
                    comma = true;
                }
                if matches!(result, JsonStringifierResult::EXCEPTION | JsonStringifierResult::NEED_STACK) {
                    return result;
                }
            }
            begin.inc();
        }
        self.unindent();
        if comma {
            self.new_line();
        }
        self.append_character(b'}');
        self.stack_pop();
        JsonStringifierResult::SUCCESS
    }

    pub unsafe fn serialize_js_receiver_slow(&self, object: DirectHandle<JSReceiver>) -> JsonStringifierResult {
        let mut contents = <DirectHandle<FixedArray>>::from_handle(self.property_list);
        if contents.is_null() {
            if !KeyAccumulator::get_keys_isolate(
                self.isolate,
                object,
                KeyCollectionMode::OwnOnly,
                ENUMERABLE_STRINGS,
                GetKeysConversion::ConvertToString,
                false,
                false,
            )
            .to_direct_handle_direct_handle_ptr(contents.p())
            {
                rt::dcheck!(self.isolate.has_exception());
                return JsonStringifierResult::EXCEPTION;
            }
        }
        self.append_character(b'{');
        self.indent();
        let mut comma = false;
        let contents_len = *Ptr::to(&mut contents.ulength()).value_move();
        for i in 0..contents_len {
            let key = Handle_2::with_object(cast::<String, Object, _, Tagged<String>>(contents.get(i)), self.isolate);
            let mut property = Handle::<Object>::new();
            if !Object::get_property_or_element(
                self.isolate,
                DirectHandle::from_direct_handle_js_receiver(object),
                DirectHandle::from_handle_string(key),
            )
            .to_2(property.p())
            {
                rt::dcheck!(self.isolate.has_exception());
                return JsonStringifierResult::EXCEPTION;
            }
            let result = self.serialize_property(cast::<JSAny, Object, _, _>(property), comma, key);
            if !comma && matches!(result, JsonStringifierResult::SUCCESS) {
                comma = true;
            }
            if matches!(result, JsonStringifierResult::EXCEPTION | JsonStringifierResult::NEED_STACK) {
                return result;
            }
        }
        self.unindent();
        if comma {
            self.new_line();
        }
        self.append_character(b'}');
        JsonStringifierResult::SUCCESS
    }

    pub unsafe fn serialize_js_proxy(&self, object: Handle_2<JSProxy>, key: Handle<Object>) -> JsonStringifierResult {
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let stack_push = self.stack_push(Handle::from_handle(object), key);
        if !matches!(stack_push, JsonStringifierResult::SUCCESS) {
            return stack_push;
        }
        let is_array = Object::is_array(DirectHandle::from_handle_js_proxy(object));
        if is_array.is_nothing() {
            return JsonStringifierResult::EXCEPTION;
        }
        if is_array.from_just() {
            let mut length_object = DirectHandle::<Object, Handle<Object>>::new();
            if !Object::get_length_from_array_like(
                self.isolate,
                DirectHandle::from_handle(cast::<JSReceiver, JSProxy, _, Handle_2<JSReceiver>>(object)),
            )
            .to_direct_handle_ptr(length_object.p())
            {
                rt::dcheck!(self.isolate.has_exception());
                return JsonStringifierResult::EXCEPTION;
            }
            let mut length: u32 = 0;
            if !Object::to_uint32(length_object.deref_object(), length.p()) {
                // Technically, we need to be able to handle lengths outside the
                // uint32_t range. However, we would run into string size overflow
                // if we tried to stringify such an array.
                self.isolate.throw(
                    self.isolate.factory().new_invalid_string_length_error().deref_object(),
                    Ptr::null(),
                    false,
                );
                return JsonStringifierResult::EXCEPTION;
            }
            self.append_character(b'[');
            self.indent();
            let result = self.serialize_array_like_slow(DirectHandle::from_handle_js_proxy(object), 0, length);
            if !matches!(result, JsonStringifierResult::SUCCESS) {
                return result;
            }
            self.unindent();
            if length > 0 {
                self.new_line();
            }
            self.append_character(b']');
        } else {
            let result = self.serialize_js_receiver_slow(DirectHandle::from_handle_js_proxy(object));
            if !matches!(result, JsonStringifierResult::SUCCESS) {
                return result;
            }
        }
        self.stack_pop();
        JsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_string_unchecked__u8_u8(src: Vector<u8>, dest: Ptr<NoExtendBuilder<u8>>) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        // DCHECK(sizeof(DestChar) >= sizeof(SrcChar));
        let mut required_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            let c = *src.index(i);
            if !do_not_escape(c) {
                if size_of::<u8>() != 1 && is_in_range_u8_u8(c, 0, 255) {
                    // The current character is a surrogate.
                    required_escaping = true;
                    dest.append_substring(src.data(), uncopied_src_index, i);
                    rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
                    let double_to_radix_buffer = array_vector(double_to_radix_chars);
                    if c as i32 <= 0xDBFF {
                        // The current character is a leading surrogate.
                        if i.wrapping_add(1) < src.size() {
                            // There is a next character.
                            let next = *src.index(i.wrapping_add(1));
                            if is_in_range_u8_u8(next, 0, 255) {
                                // The next character is a trailing surrogate, meaning this is a
                                // surrogate pair.
                                dest.append(c);
                                dest.append(next);
                                i += 1;
                            } else {
                                // The next character is not a trailing surrogate. Thus, the
                                // current character is a lone leading surrogate.
                                dest.append_c_string(c"\\u".p());
                                let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                dest.append_string(hex);
                            }
                        } else {
                            // There is no next character. Thus, the current character is a lone
                            // leading surrogate.
                            dest.append_c_string(c"\\u".p());
                            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                            dest.append_string(hex);
                        }
                    } else {
                        // The current character is a lone trailing surrogate. (If it had been
                        // preceded by a leading surrogate, we would've ended up in the other
                        // branch earlier on, and the current character would've been handled
                        // as part of the surrogate pair already.)
                        dest.append_c_string(c"\\u".p());
                        let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                        dest.append_string(hex);
                    }
                    uncopied_src_index = i.wrapping_add(1);
                } else {
                    required_escaping = true;
                    dest.append_substring(src.data(), uncopied_src_index, i);
                    // DCHECK_LT(c, 0x60);
                    dest.append_c_string(
                        (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
                    );
                    uncopied_src_index = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        dest.append_substring(src.data(), uncopied_src_index, src.size());
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn serialize_string_unchecked__u8_u16(src: Vector<u8>, dest: Ptr<NoExtendBuilder<u16>>) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        // DCHECK(sizeof(DestChar) >= sizeof(SrcChar));
        let mut required_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            let c = *src.index(i);
            if !do_not_escape(c) {
                if size_of::<u8>() != 1 && is_in_range_u8_u8(c, 0, 255) {
                    // The current character is a surrogate.
                    required_escaping = true;
                    dest.append_substring(src.data(), uncopied_src_index, i);
                    rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
                    let double_to_radix_buffer = array_vector(double_to_radix_chars);
                    if c as i32 <= 0xDBFF {
                        // The current character is a leading surrogate.
                        if i.wrapping_add(1) < src.size() {
                            // There is a next character.
                            let next = *src.index(i.wrapping_add(1));
                            if is_in_range_u8_u8(next, 0, 255) {
                                // The next character is a trailing surrogate, meaning this is a
                                // surrogate pair.
                                dest.append(c as u16);
                                dest.append(next as u16);
                                i += 1;
                            } else {
                                // The next character is not a trailing surrogate. Thus, the
                                // current character is a lone leading surrogate.
                                dest.append_c_string(c"\\u".p());
                                let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                dest.append_string(hex);
                            }
                        } else {
                            // There is no next character. Thus, the current character is a lone
                            // leading surrogate.
                            dest.append_c_string(c"\\u".p());
                            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                            dest.append_string(hex);
                        }
                    } else {
                        // The current character is a lone trailing surrogate. (If it had been
                        // preceded by a leading surrogate, we would've ended up in the other
                        // branch earlier on, and the current character would've been handled
                        // as part of the surrogate pair already.)
                        dest.append_c_string(c"\\u".p());
                        let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                        dest.append_string(hex);
                    }
                    uncopied_src_index = i.wrapping_add(1);
                } else {
                    required_escaping = true;
                    dest.append_substring(src.data(), uncopied_src_index, i);
                    // DCHECK_LT(c, 0x60);
                    dest.append_c_string(
                        (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
                    );
                    uncopied_src_index = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        dest.append_substring(src.data(), uncopied_src_index, src.size());
        required_escaping
    }

    #[inline(always)]
    pub unsafe fn serialize_string_unchecked__u16(src: Vector<u16>, dest: Ptr<NoExtendBuilder<u16>>) -> bool {
        // Assert that base::uc16 character is not truncated down to 8 bit.
        // The <base::uc16, char> version of this method must not be called.
        // DCHECK(sizeof(DestChar) >= sizeof(SrcChar));
        let mut required_escaping = false;
        let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
        let mut i: usize = 0;
        while i < src.size() {
            let c = *src.index(i);
            if !do_not_escape_u16(c) {
                if size_of::<u16>() != 1 && is_in_range_2(c, 0xD800, 0xDFFF) {
                    // The current character is a surrogate.
                    required_escaping = true;
                    dest.append_substring(src.data(), uncopied_src_index, i);
                    rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
                    let double_to_radix_buffer = array_vector(double_to_radix_chars);
                    if c <= 0xDBFF {
                        // The current character is a leading surrogate.
                        if i.wrapping_add(1) < src.size() {
                            // There is a next character.
                            let next = *src.index(i.wrapping_add(1));
                            if is_in_range_2(next, 0xDC00, 0xDFFF) {
                                // The next character is a trailing surrogate, meaning this is a
                                // surrogate pair.
                                dest.append(c);
                                dest.append(next);
                                i += 1;
                            } else {
                                // The next character is not a trailing surrogate. Thus, the
                                // current character is a lone leading surrogate.
                                dest.append_c_string(c"\\u".p());
                                let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                dest.append_string(hex);
                            }
                        } else {
                            // There is no next character. Thus, the current character is a lone
                            // leading surrogate.
                            dest.append_c_string(c"\\u".p());
                            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                            dest.append_string(hex);
                        }
                    } else {
                        // The current character is a lone trailing surrogate. (If it had been
                        // preceded by a leading surrogate, we would've ended up in the other
                        // branch earlier on, and the current character would've been handled
                        // as part of the surrogate pair already.)
                        dest.append_c_string(c"\\u".p());
                        let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                        dest.append_string(hex);
                    }
                    uncopied_src_index = i.wrapping_add(1);
                } else {
                    required_escaping = true;
                    dest.append_substring(src.data(), uncopied_src_index, i);
                    // DCHECK_LT(c, 0x60);
                    dest.append_c_string(
                        (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
                    );
                    uncopied_src_index = i.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        dest.append_substring(src.data(), uncopied_src_index, src.size());
        required_escaping
    }
}

rt::forward!(JsonStringifier as SerializeStringUnchecked<u8>: serialize_string_unchecked_(src: Vector<u8>, dest: Ptr<NoExtendBuilder<u8>>) -> bool = Self::serialize_string_unchecked__u8_u8);
rt::forward!(JsonStringifier as SerializeStringUnchecked<u16>: serialize_string_unchecked_(src: Vector<u8>, dest: Ptr<NoExtendBuilder<u16>>) -> bool = Self::serialize_string_unchecked__u8_u16);

pub trait SerializeStringUnchecked<DestChar>: Sized {
    unsafe fn serialize_string_unchecked_(src: Vector<u8>, dest: Ptr<NoExtendBuilder<DestChar>>) -> bool;
}

impl JsonStringifier {
    #[inline(always)]
    pub unsafe fn serialize_string__u16(&self, string: Tagged<String>, no_gc: Ptr<DisallowGarbageCollection>) -> bool {
        let mut required_escaping = false;
        self.append::<u16>(b'"');
        // We might be able to fit the whole escaped string in the current string
        // part, or we might need to allocate.
        let vector = string.get_char_vector_u16(no_gc);
        if self.escaped_length_if_current_part_fits(vector.size()) {
            rt::scoped!(
                NoExtendBuilder<u16>,
                no_extend =
                    NoExtendBuilder::new(self.part_ptr.cast::<u16>().add(self.current_index), self.current_index.p())
            );
            required_escaping = Self::serialize_string_unchecked__u16(vector, no_extend.p());
        } else {
            // DCHECK(encoding == String::TWO_BYTE_ENCODING || (string->is_flat() &&
            //     String::is_one_byte_representation_underneath(string)));
            let mut uncopied_src_index: usize = 0; // Index of first char not copied yet.
            let mut i: usize = 0;
            while i < vector.size() {
                let c = *vector.at(i);
                if !do_not_escape_u16(c) {
                    if size_of::<u16>() != 1 && is_in_range_2(c, 0xD800, 0xDFFF) {
                        // The current character is a surrogate.
                        required_escaping = true;
                        self.append_substring(vector.data(), uncopied_src_index, i);
                        rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
                        let double_to_radix_buffer = array_vector(double_to_radix_chars);
                        if c <= 0xDBFF {
                            // The current character is a leading surrogate.
                            if i.wrapping_add(1) < vector.size() {
                                // There is a next character.
                                let next = *vector.at(i.wrapping_add(1));
                                if is_in_range_2(next, 0xDC00, 0xDFFF) {
                                    // The next character is a trailing surrogate, meaning this is a
                                    // surrogate pair.
                                    self.append_u16::<u16>(c);
                                    self.append_u16::<u16>(next);
                                    i += 1;
                                } else {
                                    // The next character is not a trailing surrogate. Thus, the
                                    // current character is a lone leading surrogate.
                                    self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"\\u\0")));
                                    let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                    self.append_string(hex);
                                }
                            } else {
                                // There is no next character. Thus, the current character is a
                                // lone leading surrogate.
                                self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"\\u\0")));
                                let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                                self.append_string(hex);
                            }
                        } else {
                            // The current character is a lone trailing surrogate. (If it had
                            // been preceded by a leading surrogate, we would've ended up in the
                            // other branch earlier on, and the current character would've been
                            // handled as part of the surrogate pair already.)
                            self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"\\u\0")));
                            let hex = double_to_radix_string_view(c as f64, 16, double_to_radix_buffer);
                            self.append_string(hex);
                        }
                        uncopied_src_index = i.wrapping_add(1);
                    } else {
                        required_escaping = true;
                        self.append_substring(vector.data(), uncopied_src_index, i);
                        // DCHECK_LT(c, 0x60);
                        self.append_c_string_i8(
                            (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize),
                        );
                        uncopied_src_index = i.wrapping_add(1);
                    }
                }
                i = i.wrapping_add(1);
            }
            self.append_substring(vector.data(), uncopied_src_index, vector.size());
        }
        self.append::<u16>(b'"');
        required_escaping
    }
}

pub trait GetCharVector<Char>: Sized {
    unsafe fn get_char_vector(&self, no_gc: Ptr<DisallowGarbageCollection>) -> Vector<Char>;
}

impl<DestChar: Copy> SerializeString<u8, DestChar, false> for JsonStringifier
where
    Self: SerializeStringUnchecked<DestChar>,
{
    #[inline(always)]
    unsafe fn serialize_string_(&self, string: Tagged<String>, no_gc: Ptr<DisallowGarbageCollection>) -> bool {
        JsonStringifier::serialize_string__u8::<DestChar>(self, string, no_gc)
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
    unsafe fn serialize_string_(&self, string: Tagged<String>, no_gc: Ptr<DisallowGarbageCollection>) -> bool {
        JsonStringifier::serialize_string_::<SrcChar, DestChar>(self, string, no_gc)
    }
}

rt::forward!(JsonStringifier as SerializeString<u16, u16, false>: serialize_string_(&self, string: Tagged<String>, no_gc: Ptr<DisallowGarbageCollection>) -> bool = Self::serialize_string__u16);

impl JsonStringifier {
    /// Tries to do fast-path serialization for a property key, and returns whether
    /// it was successful.
    pub unsafe fn try_serialize_simple_property_key_u8(
        &self,
        key: Tagged<String>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> bool {
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        if key.map().base.base.ne(roots.internalized_one_byte_string_map().base.base.base) {
            return false;
        }
        if !self.key_cache.contains(key) {
            return false;
        }
        let length = key.length() as usize;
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
        if !self.current_part_can_fit(required_length) {
            return false;
        }
        rt::scoped!(
            NoExtendBuilder<u8>,
            no_extend =
                NoExtendBuilder::new(self.part_ptr.cast::<u8>().add(self.current_index), self.current_index.p())
        );
        no_extend.append(b'"');
        let chars = Vector::with_data(
            cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(key).get_chars(*no_gc),
            copy_length,
        );
        // DCHECK_LE(reinterpret_cast<Address>(chars.end()), key.address() + key->Size());
        no_extend.append_chars(chars, length);
        no_extend.append(b'"');
        no_extend.append(b':');
        true
    }

    pub unsafe fn try_serialize_simple_property_key_u16(
        &self,
        key: Tagged<String>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> bool {
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        if key.map().base.base.ne(roots.internalized_one_byte_string_map().base.base.base) {
            return false;
        }
        if !self.key_cache.contains(key) {
            return false;
        }
        let length = key.length() as usize;
        let copy_length = length;
        // Add three for the quote marks and colon, to determine how much output space
        // is needed. We might actually require a little less output space than this,
        // depending on how much rounding happened above, but it's more important to
        // compute the requirement quickly than to be precise.
        let required_length = copy_length + 3;
        if !self.current_part_can_fit(required_length) {
            return false;
        }
        rt::scoped!(
            NoExtendBuilder<u16>,
            no_extend =
                NoExtendBuilder::new(self.part_ptr.cast::<u16>().add(self.current_index), self.current_index.p())
        );
        no_extend.append(b'"' as u16);
        let chars = Vector::with_data(
            cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(key).get_chars(*no_gc),
            copy_length,
        );
        // DCHECK_LE(reinterpret_cast<Address>(chars.end()), key.address() + key->Size());
        no_extend.append_chars(chars, length);
        no_extend.append(b'"' as u16);
        no_extend.append(b':' as u16);
        true
    }

    #[inline(always)]
    pub unsafe fn new_line(&self) {
        if self.gap.is_null() {
            return;
        }
        self.new_line_outline();
    }

    #[inline(never)]
    pub unsafe fn new_line_outline(&self) {
        self.append_character(b'\n');
        let mut i: i32 = 0;
        while i < self.indent {
            self.append_c_string_u16(self.gap);
            i += 1;
        }
    }

    #[inline(always)]
    pub unsafe fn separator(&self, first: bool) {
        if !first {
            self.append_character(b',');
        }
        self.new_line();
    }

    #[inline(always)]
    pub unsafe fn serialize_deferred_key(&self, deferred_comma: bool, deferred_key: Handle<Object>) {
        self.separator(!deferred_comma);
        let string_key = cast::<String, Object, _, Handle_2<String>>(deferred_key);
        let no_gc = DisallowGarbageCollection::new();
        let wrote_simple: bool = if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            self.try_serialize_simple_property_key_u8(string_key.deref(), no_gc.p())
        } else {
            self.try_serialize_simple_property_key_u16(string_key.deref(), no_gc.p())
        };
        if !wrote_simple {
            let required_escaping = self.serialize_string::<false>(string_key);
            if !required_escaping {
                self.key_cache.try_insert(string_key.deref());
            }
            self.append_character(b':');
        }
        if !self.gap.is_null() {
            self.append_character(b' ');
        }
    }
}

pub trait SerializeString<SrcChar, DestChar, const RAW_JSON: bool>: Sized {
    unsafe fn serialize_string_(&self, string: Tagged<String>, no_gc: Ptr<DisallowGarbageCollection>) -> bool;
}

impl JsonStringifier {
    #[inline(never)]
    pub unsafe fn extend(&self) {
        if self.part_length >= String::MAX_LENGTH as usize {
            // Set the flag and carry on. Delay throwing the exception till the end.
            self.m().current_index = 0;
            self.m().overflowed = true;
            return;
        }
        self.m().part_length = self.part_length.wrapping_mul(Self::PART_LENGTH_GROWTH_FACTOR);
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            let tmp_ptr = rt::operator_new_array(rt::array_size::<u8>(self.part_length, 0)).cast::<u8>();
            rt::memcpy(tmp_ptr.cast::<rt::c_void>(), self.one_byte_ptr.cast::<rt::c_void>(), self.current_index);
            if self.one_byte_ptr != self.one_byte_array.p().cast() {
                if !self.one_byte_ptr.is_null() {
                    rt::operator_delete_array(self.one_byte_ptr.cast::<rt::c_void>());
                }
            }
            self.m().one_byte_ptr = tmp_ptr;
            self.m().part_ptr = self.one_byte_ptr.cast();
        } else {
            let tmp_ptr = rt::operator_new_array(rt::array_size::<u16>(self.part_length, 0)).cast::<u16>();
            let mut i: u32 = 0;
            while (i as usize) < self.current_index {
                *tmp_ptr.offset(i as isize).m() = *self.two_byte_ptr.offset(i as isize);
                i = i.wrapping_add(1);
            }
            if !self.two_byte_ptr.is_null() {
                rt::operator_delete_array(self.two_byte_ptr.cast::<rt::c_void>());
            }
            self.m().two_byte_ptr = tmp_ptr;
            self.m().part_ptr = self.two_byte_ptr.cast();
        }
    }

    #[inline(never)]
    pub unsafe fn change_encoding(&self) {
        self.m().encoding = StringEncoding::TWO_BYTE_ENCODING;
        self.m().two_byte_ptr = rt::operator_new_array(rt::array_size::<u16>(self.part_length, 0)).cast();
        let mut i: u32 = 0;
        while (i as usize) < self.current_index {
            *self.two_byte_ptr.offset(i as isize).m() = *self.one_byte_ptr.offset(i as isize) as u16;
            i = i.wrapping_add(1);
        }
        self.m().part_ptr = self.two_byte_ptr.cast();
        if self.one_byte_ptr != self.one_byte_array.p().cast() {
            if !self.one_byte_ptr.is_null() {
                rt::operator_delete_array(self.one_byte_ptr.cast::<rt::c_void>());
            }
        }
        self.m().one_byte_ptr = Ptr::null();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutBuffer<Char> {
    pub allocator: Ptr<AccountingAllocator>,
    pub stack_buffer: [Char; STACK_BUFFER_SIZE],
    pub stack_buffer_size: usize,
    pub cur: Ptr<Char>,
    pub segment_end: Ptr<Char>,
    pub zone: OptionalZone,
    pub segments: optional<
        ZoneList<Vector<Char>>,
        __optional_move_base<ZoneList<Vector<Char>>, OptionalDestructBaseTrue<ZoneList<Vector<Char>>>>,
    >,
}

impl<Char: Copy> OutBuffer<Char> {
    #[inline]
    pub unsafe fn destroy(&self) { self.zone.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, allocator: Ptr<AccountingAllocator>) {
        self.m().allocator = allocator;
        self.m().zone = OptionalZone::new();
        self.m().segments = optional::<
            ZoneList<Vector<Char>>,
            __optional_move_base<ZoneList<Vector<Char>>, OptionalDestructBaseTrue<ZoneList<Vector<Char>>>>,
        >::new();
        self.m().cur = self.stack_buffer.p().cast();
        self.m().segment_end = self.cur.add(STACK_BUFFER_SIZE);
    }

    #[inline]
    pub unsafe fn append(&self, chars: Ptr<u8>, length: usize)
    where
        *mut Char: CopyChars<u8>,
    {
        // DCHECK_GE(segment_free_chars(), length);
        <*mut Char as CopyChars<u8>>::copy_chars(self.cur.raw(), chars.raw(), length);
        self.m().cur = self.cur.add(length);
    }

    /// For several appends in a row: the place where the next character goes.
    /// Everything up to {cursor} was written, and there was capacity for it.
    #[inline]
    pub unsafe fn cursor(&self) -> Ptr<Char> { self.cur }

    #[inline]
    pub unsafe fn set_cursor(&self, cursor: Ptr<Char>) {
        // DCHECK_LE(cur, cursor);
        // DCHECK_LE(cursor, segment_end);
        self.m().cur = cursor;
    }

    /// The same as set_cursor and ensure_capacity, but the buffer itself is only
    /// touched if it has to be extended. Then {cursor} moves.
    #[inline(always)]
    pub unsafe fn ensure_capacity_at(&self, cursor: Ptr<Ptr<Char>>, size: usize) -> bool {
        // DCHECK_LE(cur, cursor);
        // DCHECK_LE(cursor, segment_end);
        if size <= rt::ptr_diff(self.segment_end, *cursor) as usize {
            return true;
        }
        self.m().cur = *cursor;
        if !self.ensure_capacity(size) {
            return false;
        }
        *cursor.m() = self.cur;
        true
    }

    #[inline]
    pub unsafe fn ensure_capacity(&self, size: usize) -> bool {
        if size <= self.segment_free_chars() {
            return true;
        }
        if size > String::MAX_LENGTH as usize {
            return false;
        }
        self.extend(size);
        // DCHECK_GE(CurSegmentCapacity(), size);
        true
    }

    #[inline]
    pub unsafe fn length(&self) -> usize {
        if self.zone_used() {
            // DCHECK_GT(segments->length(), 0);
            let mut length = self.stack_buffer_size;
            for i in 0..self.segments.arrow().length().wrapping_sub(1) {
                length = length.wrapping_add(self.segments.arrow().at(i).size());
            }
            length = length.wrapping_add(self.cur_segment_length());
            length
        } else {
            self.stack_buffer_length()
        }
    }

    #[inline]
    pub unsafe fn copy_to<Dst: Copy>(&self, mut dst: Ptr<Dst>)
    where
        *mut Dst: CopyChars<Char>,
    {
        if self.zone_used() {
            // Copy stack segment.
            <*mut Dst as CopyChars<Char>>::copy_chars(
                dst.raw(),
                self.stack_buffer.p().raw() as *const Char,
                self.stack_buffer_size,
            );
            dst = dst.add(self.stack_buffer_size);
            // Copy full segments.
            // DCHECK_GT(segments->length(), 0);
            let mut i: i32 = 0;
            while i < self.segments.arrow_mut_2().length().wrapping_sub(1) {
                let segment = *self.segments.value_mut().index(i);
                let segment_length = segment.size();
                <*mut Dst as CopyChars<Char>>::copy_chars(dst.raw(), segment.begin().raw(), segment_length);
                dst = dst.add(segment_length);
                i += 1;
            }
            // Copy last (partially filled) segment.
            let segment = *self.segments.arrow_mut_2().last();
            <*mut Dst as CopyChars<Char>>::copy_chars(dst.raw(), segment.begin().raw(), self.cur_segment_length());
        } else {
            // Copy (partially filled) stack segment.
            <*mut Dst as CopyChars<Char>>::copy_chars(
                dst.raw(),
                self.stack_buffer.p().raw() as *const Char,
                self.stack_buffer_length(),
            );
        }
    }

    #[inline(never)]
    pub unsafe fn extend(&self, min_size: usize) {
        if self.zone_used() {
            self.segments.arrow_mut_2().last().truncate(self.cur_segment_length());
        } else {
            self.m().stack_buffer_size = self.stack_buffer_length();
            self.zone.emplace(self.allocator.p(), JSON_STRINGIFIER_ZONE_NAME.p());
            self.segments.emplace(Ptr::to(&mut 1), Ptr::to(&mut self.zone.value_mut_2()));
        }
        let new_segment_size = min_size.max(self.segment_capacity(self.segments.arrow_mut_2().length() as usize));
        (*self.segments.arrow_mut_2()).add(
            Ptr::to(&mut self.zone.arrow_mut().allocate_vector::<Char>(new_segment_size)),
            self.zone.value_mut_2(),
        );
        self.m().cur = self.segments.arrow_mut_2().last().begin();
        self.m().segment_end = self.segments.arrow_mut_2().last().end();
    }

    #[inline(always)]
    pub unsafe fn segment_free_chars(&self) -> usize { rt::ptr_diff(self.segment_end, self.cur) as usize }

    #[inline(always)]
    // DCHECK(!zone_used());
    pub unsafe fn stack_buffer_length(&self) -> usize {
        rt::ptr_diff(self.cur, self.stack_buffer.p().cast::<Char>()) as usize
    }

    #[inline(always)]
    // DCHECK(zone_used());
    pub unsafe fn cur_segment_length(&self) -> usize {
        rt::ptr_diff(self.cur, self.segments.arrow().last().begin()) as usize
    }

    #[inline(always)]
    pub unsafe fn segment_capacity(&self, segment: usize) -> usize {
        1u32.wrapping_shl(
            segment.wrapping_add(INITIAL_SEGMENT_SIZE_HIGHEST_BIT as usize).min(MAX_SEGMENT_SIZE_HIGHEST_BIT as usize)
                as u32,
        ) as usize
    }

    #[inline(always)]
    pub unsafe fn zone_used(&self) -> bool { self.zone.base.has_value() }
}

impl OutBuffer<u8> {
    #[inline(always)]
    pub unsafe fn append_character(&self, c: i8) {
        // DCHECK_GE(segment_free_chars(), 1);
        let v = self.cur;
        self.m().cur = v.add(1);
        *v.m() = c as u8;
    }

    pub unsafe fn ensure_capacity_raw(p0: *mut Self, p1: usize) -> bool { (*p0).ensure_capacity(p1) }
}

impl OutBuffer<u16> {
    #[inline(always)]
    pub unsafe fn append_character(&self, c: i8) {
        // DCHECK_GE(segment_free_chars(), 1);
        let v = self.cur;
        self.m().cur = v.add(1);
        *v.m() = c as u16;
    }
}

pub const INITIAL_SEGMENT_SIZE_HIGHEST_BIT: u8 = 11;

pub const MAX_SEGMENT_SIZE_HIGHEST_BIT: u8 = 15;

pub const STACK_BUFFER_SIZE: usize = (1 * KB) as usize;

rt::forward!(OutBuffer<u8> as AppendCharacter: append_character(&self, c: i8) = Self::append_character);
rt::forward!(OutBuffer<u16> as AppendCharacter: append_character(&self, c: i8) = Self::append_character);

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
    pub object: TaggedUnion<UnionStringFixedArrayBase, TaggedObject>,
    pub bytes: [u64; 2],
}

impl ContinuationRecord {
    #[inline(always)]
    pub unsafe fn js_array_value(&self) -> Ptr<ContinuationRecordStruct> {
        Ptr::new(&raw const self.bytes as *mut ContinuationRecordStruct)
    }

    #[inline(always)]
    pub unsafe fn js_object_value(&self) -> Ptr<ContinuationRecordStruct_2> {
        Ptr::new(&raw const self.bytes as *mut ContinuationRecordStruct_2)
    }

    #[inline(always)]
    pub unsafe fn object_key_value(&self) -> Ptr<ContinuationRecordStruct_3> {
        Ptr::new(&raw const self.bytes as *mut ContinuationRecordStruct_3)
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

impl ContinuationRecord {
    #[inline]
    pub unsafe fn for_simple_object(obj: TaggedUnion<JSAny, TaggedObject>) -> Self {
        Self::with_index(ContinuationRecordType::SimpleObject, TaggedUnion::from_tagged_union_3(obj), 0, 0)
    }

    #[inline]
    // DCHECK(Is<JSArray>(obj));
    pub unsafe fn for_js_array(obj: TaggedUnion<JSAny, TaggedObject>) -> Self {
        Self::with_index(ContinuationRecordType::Array, TaggedUnion::from_tagged_union_3(obj), 0, 0)
    }

    #[inline]
    pub unsafe fn for_js_object(obj: TaggedUnion<JSAny, TaggedObject>) -> Self {
        // DCHECK(Is<JSObject>(obj));
        Self::with_descriptor_idx(
            ContinuationRecordType::Object,
            TaggedUnion::from_tagged_union_3(obj),
            0,
            0,
            0,
            0,
            Tagged::new(),
        )
    }

    #[inline]
    pub unsafe fn for_object_key(key: Tagged<String>, comma: bool) -> Self {
        Self::new(ContinuationRecordType::ObjectKey, TaggedUnion::from_tagged(key), comma)
    }

    #[inline]
    pub unsafe fn with_index(
        type_: ContinuationRecordType,
        obj: TaggedUnion<UnionStringFixedArrayBase, TaggedObject>,
        index: u32,
        length: u32,
    ) -> Self {
        let this = Self { type_, object: obj, bytes: [0; 2] };
        *this.js_array_value().m() = ContinuationRecordStruct { index, length };
        this
    }

    #[inline]
    pub unsafe fn with_descriptor_idx(
        type_: ContinuationRecordType,
        obj: TaggedUnion<UnionStringFixedArrayBase, TaggedObject>,
        descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
    ) -> Self {
        let this = Self { type_, object: obj, bytes: [0; 2] };
        *this.js_object_value().m() = ContinuationRecordStruct_2 {
            descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
        };
        this
    }

    #[inline]
    pub unsafe fn type_(&self) -> ContinuationRecordType { self.type_ }

    #[inline]
    pub unsafe fn object(&self) -> TaggedUnion<UnionStringFixedArrayBase, TaggedObject> { self.object }

    #[inline]
    // DCHECK_EQ(type(), Type::SimpleObject);
    pub unsafe fn simple_object(&self) -> TaggedUnion<JSAny, TaggedObject> {
        cast::<JSAny, UnionStringFixedArrayBase, _, _>(self.object)
    }

    #[inline]
    // DCHECK_EQ(type(), Type::kArray);
    pub unsafe fn js_array(&self) -> Tagged<JSArray> { cast::<JSArray, UnionStringFixedArrayBase, _, _>(self.object) }

    #[inline]
    // DCHECK_EQ(type(), Type::ArrayResume);
    pub unsafe fn array_elements(&self) -> Tagged<FixedArrayBase> {
        cast::<FixedArrayBase, UnionStringFixedArrayBase, _, _>(self.object)
    }

    #[inline]
    // DCHECK(type() == Type::kObject || IsObjectResumeType(type()));
    pub unsafe fn js_object(&self) -> Tagged<JSObject> {
        cast::<JSObject, UnionStringFixedArrayBase, _, _>(self.object)
    }

    #[inline]
    // DCHECK_EQ(type(), Type::ObjectKey);
    pub unsafe fn object_key(&self) -> Tagged<String> { cast::<String, UnionStringFixedArrayBase, _, _>(self.object) }

    #[inline]
    // DCHECK_EQ(type(), Type::ArrayResume);
    pub unsafe fn array_index(&self) -> u32 { self.js_array_value().index }

    pub unsafe fn array_index_raw(p0: *const Self) -> u32 { (*p0).array_index() }

    #[inline]
    pub unsafe fn set_array_index(&self, index: u32) {
        rt::dcheck!(matches!(self.type_(), ContinuationRecordType::ArrayResume));
        self.js_array_value().m().index = index;
    }

    pub unsafe fn set_array_index_raw(p0: *mut Self, p1: u32) { (*p0).set_array_index(p1) }

    #[inline]
    // DCHECK_EQ(type(), Type::ArrayResume);
    pub unsafe fn array_length(&self) -> u32 { self.js_array_value().length }

    pub unsafe fn array_length_raw(p0: *const Self) -> u32 { (*p0).array_length() }

    #[inline]
    // DCHECK(IsObjectResumeType(type()));
    pub unsafe fn object_descriptor_idx(&self) -> u16 { self.js_object_value().descriptor_idx }

    pub unsafe fn object_descriptor_idx_raw(p0: *const Self) -> u16 { (*p0).object_descriptor_idx() }

    #[inline]
    pub unsafe fn set_object_descriptor_idx(&self, descriptor_idx: u16) {
        // DCHECK(IsObjectResumeType(type()));
        self.js_object_value().m().descriptor_idx = descriptor_idx;
    }

    pub unsafe fn set_object_descriptor_idx_raw(p0: *mut Self, p1: u16) { (*p0).set_object_descriptor_idx(p1) }

    #[inline]
    // DCHECK(IsObjectResumeType(type()));
    pub unsafe fn object_nof_descriptors(&self) -> u16 { self.js_object_value().nof_descriptors }

    pub unsafe fn object_nof_descriptors_raw(p0: *const Self) -> u16 { (*p0).object_nof_descriptors() }

    #[inline]
    // DCHECK(IsObjectResumeType(type()));
    pub unsafe fn object_in_object_properties(&self) -> u8 { self.js_object_value().in_object_properties }

    pub unsafe fn object_in_object_properties_raw(p0: *const Self) -> u8 { (*p0).object_in_object_properties() }

    #[inline]
    // DCHECK(IsObjectResumeType(type()));
    pub unsafe fn object_in_object_properties_start(&self) -> u8 { self.js_object_value().in_object_properties_start }

    pub unsafe fn object_in_object_properties_start_raw(p0: *const Self) -> u8 {
        (*p0).object_in_object_properties_start()
    }

    #[inline]
    // DCHECK(IsObjectResumeType(type()));
    pub unsafe fn object_descriptors(&self) -> Tagged<DescriptorArray> { self.js_object_value().descriptors }

    pub unsafe fn object_descriptors_raw(p0: *const Self) -> Tagged<DescriptorArray> { (*p0).object_descriptors() }

    #[inline]
    // DCHECK_EQ(type(), Type::ObjectKey);
    pub unsafe fn object_key_comma(&self) -> bool { self.object_key_value().comma }

    #[inline]
    pub unsafe fn new(
        type_: ContinuationRecordType,
        obj: TaggedUnion<UnionStringFixedArrayBase, TaggedObject>,
        comma: bool,
    ) -> Self {
        let this = Self { type_, object: obj, bytes: [0; 2] };
        *this.object_key_value().m() = ContinuationRecordStruct_3 { comma };
        this
    }
}

/// The worst case length of an escaped character is 6. Shifting the string
/// length left by 3 is a more pessimistic estimate, but faster to calculate.
#[inline]
pub unsafe fn max_escaped_string_length(length: usize) -> usize { length << 3 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifier<Char> {
    pub isolate: Ptr<Isolate>,
    pub buffer: OutBuffer<Char>,
    pub stack: SmallVector<ContinuationRecord, 16>,
    /// The object or array to serialize next, if the last result was JS_OBJECT or
    /// JS_ARRAY.
    pub next: TaggedUnion<JSAny, TaggedObject>,
    pub interrupt_budget: u32,
    pub initial_jsobject_proto: TaggedHeapObject,
    pub initial_jsarray_proto: TaggedHeapObject,
}

impl<Char: Copy> FastJsonStringifier<Char> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.stack.destroy();
        self.buffer.destroy();
    }

    #[inline]
    pub unsafe fn result_length(&self) -> usize { self.buffer.length() }

    #[inline]
    pub unsafe fn copy_result_to<DstChar: Copy>(&self, out_buffer: Ptr<DstChar>)
    where
        *mut DstChar: CopyChars<Char>,
    {
        self.buffer.copy_to::<DstChar>(out_buffer);
    }

    #[inline(always)]
    pub unsafe fn separator_unchecked(&self, comma: bool)
    where
        OutBuffer<Char>: AppendCharacter,
    {
        if comma {
            self.append_character_unchecked(b',' as i8);
        }
    }

    #[inline(always)]
    pub unsafe fn separator(&self, comma: bool)
    where
        OutBuffer<Char>: AppendCharacter,
    {
        if comma {
            self.append_character(b',' as i8);
        }
    }

    /// Pushes a continuation record. It is made in place, and also read field by
    /// field: a copy is a few wide loads of fields that were just written, which
    /// have to wait until all of the fields have left the CPU's store buffer.
    #[inline(always)]
    pub unsafe fn push_record_fixed_array_base(
        &self,
        args: ContinuationRecordType,
        args_2: Tagged<FixedArrayBase>,
        args_3: u32,
        args_4: u32,
    ) {
        self.stack.resize_no_init(self.stack.size().wrapping_add(1));
        rt::new_at(
            self.stack.back_mut(),
            ContinuationRecord::with_index(args, TaggedUnion::from_tagged(args_2), args_3, args_4),
        );
    }

    #[inline(always)]
    pub unsafe fn push_record(
        &self,
        args: ContinuationRecordType,
        args_2: Tagged<JSObject>,
        args_3: u16,
        args_4: u16,
        args_5: u8,
        args_6: u8,
        args_7: Tagged<DescriptorArray>,
    ) {
        self.stack.resize_no_init(self.stack.size().wrapping_add(1));
        rt::new_at(
            self.stack.back_mut(),
            ContinuationRecord::with_descriptor_idx(
                args,
                TaggedUnion::from_tagged(args_2),
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn push_record_for_fast_object(&self, obj: Tagged<JSObject>, map: Tagged<Map>) {
        self.push_record(
            ContinuationRecordType::ObjectResume_FastIterable,
            obj,
            0,
            map.number_of_own_descriptors() as u16,
            map.get_in_object_properties() as u8,
            map.get_in_object_properties_start_in_words(),
            map.instance_descriptors(),
        );
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity(&self, size: usize) -> bool { self.buffer.ensure_capacity(size) }

    #[inline(always)]
    pub unsafe fn append_character_unchecked(&self, c: i8)
    where
        OutBuffer<Char>: AppendCharacter,
    {
        <OutBuffer<Char> as AppendCharacter>::append_character(&self.buffer, c);
    }

    #[inline(always)]
    pub unsafe fn append_character(&self, c: i8)
    where
        OutBuffer<Char>: AppendCharacter,
    {
        self.ensure_capacity(1);
        // DCHECK(ok);  // Extending by 1 character will never fail.
        self.append_character_unchecked(c);
    }

    #[inline(always)]
    pub unsafe fn append_c_string_literal_unchecked<const N: usize>(&self, literal: Ptr<[i8; N]>)
    where
        *mut Char: CopyChars<u8>,
    {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        let chars = literal.cast::<u8>();
        self.buffer.append(chars, length);
    }

    #[inline(always)]
    pub unsafe fn append_c_string_literal<const N: usize>(&self, literal: Ptr<[i8; N]>)
    where
        *mut Char: CopyChars<u8>,
    {
        // Note that the literal contains the zero char.
        let length: usize = N - 1;
        self.ensure_capacity(length);
        // DCHECK(ok);  // Will never fail (static_asserted above).
        self.append_c_string_literal_unchecked::<N>(literal);
    }

    /// Appends {chars} between double quotes, and a colon if they are a key. The
    /// caller has ensured capacity for the worst case. Returns whether characters
    /// needed escaping.
    #[inline(always)]
    pub unsafe fn append_quoted_string<const IS_KEY: bool, SrcChar: Copy>(
        &self,
        chars: Ptr<SrcChar>,
        length: usize,
        no_gc: DisallowGarbageCollection,
    ) -> bool
    where
        Self: WriteQuotedString<Char, SrcChar, IS_KEY>,
    {
        let mut cursor = self.buffer.cursor();
        let needs_escaping =
            <Self as WriteQuotedString<Char, SrcChar, IS_KEY>>::write_quoted_string(cursor.p(), chars, length, no_gc);
        self.buffer.set_cursor(cursor);
        needs_escaping
    }

    #[inline(always)]
    pub unsafe fn write_literal<const N: usize>(cursor: Ptr<Ptr<Char>>, literal: Ptr<[i8; N]>)
    where
        *mut Char: CopyChars<u8>,
    {
        // Note that the literal contains the zero char.
        <*mut Char as CopyChars<u8>>::copy_chars((*cursor).raw(), literal.raw() as *const u8, N - 1);
        *cursor.m() = (*cursor).add(N - 1);
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.buffer.construct(isolate.allocator());
        self.stack.construct();
        self.m().next = TaggedUnion::<JSAny, TaggedObject>::new();
        self.m().interrupt_budget = GLOBAL_INTERRUPT_BUDGET;
        self.m().initial_jsobject_proto = TaggedHeapObject::new();
        self.m().initial_jsarray_proto = TaggedHeapObject::new();
    }

    #[inline(always)]
    pub unsafe fn serialize_smi(&self, object: TaggedSmi)
    where
        Self: WriteSmi<Char>,
    {
        self.ensure_capacity(MAX_SMI_LENGTH as usize);
        // DCHECK(ok);  // Extending by so few characters will never fail.
        let mut cursor = self.buffer.cursor();
        <Self as WriteSmi<Char>>::write_smi(cursor.p(), object);
        self.buffer.set_cursor(cursor);
    }

    pub unsafe fn serialize_double(&self, number: f64)
    where
        *mut Char: CopyChars<u8>,
        Self: WriteNumber<Char, 100, 100>,
    {
        if isinf_f64(number) || isnan_f64(number) {
            self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
            return;
        }
        self.ensure_capacity(FAST_JSON_STRINGIFIER_SERIALIZE_DOUBLE_BUFFER_SIZE as usize);
        // DCHECK(ok);  // Extending by so few characters will never fail.
        let mut cursor = self.buffer.cursor();
        <Self as WriteNumber<Char, 100, 100>>::write_number(cursor.p(), move |buffer: Vector<i8>| {
            double_to_string_view(number, buffer)
        });
        self.buffer.set_cursor(cursor);
    }

    pub unsafe fn serialize_object_key_as(
        &self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierObjectKeyResult
    where
        OutBuffer<Char>: AppendCharacter,
        Self: WriteQuotedString<Char, u8, true>,
    {
        let string = cast::<ExternalOneByteString, String, _, Tagged<ExternalOneByteString>>(obj);
        let chars = string.get_chars();
        let length = string.length();
        if !self.ensure_capacity(max_escaped_string_length(length as usize).wrapping_add(KEY_EXTRA_LENGTH as usize)) {
            return FastJsonStringifierObjectKeyResult::SlowPath;
        }
        self.separator_unchecked(comma);
        let needs_escaping = self.append_quoted_string::<true, u8>(chars, length as usize, *no_gc);
        // DCHECK_IMPLIES(needs_escaping, !is_fast_key(obj, no_gc));
        if size_of::<u8>() == 1 && !needs_escaping {
            FastJsonStringifierObjectKeyResult::Success
        } else {
            FastJsonStringifierObjectKeyResult::SlowKey
        }
    }

    pub unsafe fn serialize_object_key_as_seq_one_byte_string(
        &self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierObjectKeyResult
    where
        OutBuffer<Char>: AppendCharacter,
        Self: WriteQuotedString<Char, u8, true>,
    {
        let string = cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(obj);
        let chars = string.get_chars(*no_gc);
        let length = string.length();
        if !self.ensure_capacity(max_escaped_string_length(length as usize).wrapping_add(KEY_EXTRA_LENGTH as usize)) {
            return FastJsonStringifierObjectKeyResult::SlowPath;
        }
        self.separator_unchecked(comma);
        let needs_escaping = self.append_quoted_string::<true, u8>(chars, length as usize, *no_gc);
        // DCHECK_IMPLIES(needs_escaping, !is_fast_key(obj, no_gc));
        if size_of::<u8>() == 1 && !needs_escaping {
            FastJsonStringifierObjectKeyResult::Success
        } else {
            FastJsonStringifierObjectKeyResult::SlowKey
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_string_external_one_byte_string(
        &self,
        obj: TaggedHeapObject,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult
    where
        Self: WriteQuotedString<Char, u8, false>,
    {
        let string = cast::<ExternalOneByteString, HeapObject, _, Tagged<ExternalOneByteString>>(obj);
        let chars = string.get_chars();
        let length = string.length();
        // 2x double quote
        let max_length = max_escaped_string_length(length as usize).wrapping_add(2);
        if !self.ensure_capacity(max_length) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        self.append_quoted_string::<false, u8>(chars, length as usize, *no_gc);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_string_seq_one_byte_string(
        &self,
        obj: TaggedHeapObject,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult
    where
        Self: WriteQuotedString<Char, u8, false>,
    {
        let string = cast::<SeqOneByteString, HeapObject, _, Tagged<SeqOneByteString>>(obj);
        let chars = string.get_chars(*no_gc);
        let length = string.length();
        // 2x double quote
        let max_length = max_escaped_string_length(length as usize).wrapping_add(2);
        if !self.ensure_capacity(max_length) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        self.append_quoted_string::<false, u8>(chars, length as usize, *no_gc);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(never)]
    pub unsafe fn serialize_js_primitive_wrapper(
        &self,
        obj: Tagged<JSPrimitiveWrapper>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult
    where
        *mut Char: CopyChars<u8>,
        Self: WriteQuotedString<Char, u8, false> + WriteSmi<Char> + WriteNumber<Char, 100, 100>,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure<Char>: CallWithStr,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<Char>: CallWithStrExternalTwoByteString,
    {
        // TODO(pthier): Consider extending IsStringWrapperToPrimitive to also cover
        // toString() and all JSPrimitiveWrappers to avoid some of the checks here.
        if may_have_interesting_properties(self.isolate, Tagged::from_tagged(obj)) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        let raw = obj.value();
        if is_symbol(raw.base) {
            // Symbol object wrapper is treated as a regular object.
            let map = obj.map();
            // Check that object has no own properties.
            if !obj.has_fast_properties() {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            if map.number_of_own_descriptors() != 0 {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            // Check that object has no elements.
            let roots = ReadOnlyRoots::from_isolate(self.isolate);
            let elements = obj.elements();
            if elements.base.base.ne(roots.empty_fixed_array().base.base.base)
                && elements.base.base.ne(roots.empty_slow_element_dictionary().base.base.base)
            {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"{}\0")));
            return FastJsonStringifierResult::SUCCESS;
        } else if is_string(raw.base) {
            if !Protectors::is_string_wrapper_to_primitive_intact(self.isolate) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            // We only fetch data properties in get_builtin, but GCMole doesn't know
            // that and assumes GCs can happen.
            // Check that toString() on the prototype chain is the expected builtin.
            if get_builtin(
                self.isolate,
                Tagged::from_tagged(obj),
                DirectHandle::from_handle_internalized_string(self.isolate.factory().to_string_string()),
            ) != builtin::StringPrototypeToString
            {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            let mut string = cast::<String, JSAny, _, Tagged<String>>(raw);
            loop {
                let result =
                    string.dispatch_to_specific_type(Ptr::to(&mut OverloadSerializeJSPrimitiveWrapperClosure::new(
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5::<Char> { no_gc, this_: self.p() },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure::<Char> { no_gc, this_: self.p() },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6::<Char> { no_gc, this_: self.p() },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2::<Char> { no_gc, this_: self.p() },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7::<Char> {
                            string: string.p(),
                            _of: PhantomData,
                        },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3::<Char> { _empty: 0, _of: PhantomData },
                        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4::<Char> { _empty: 0, _of: PhantomData },
                    )));
                if !matches!(result, FastJsonStringifierResult::UNDEFINED) {
                    return result;
                }
            }
        } else if is_number(raw.base) {
            // We only fetch data properties in get_builtin, but GCMole doesn't know
            // that and assumes GCs can happen.
            // Check that valueOf() on the prototype chain is the expected builtin.
            if get_builtin(
                self.isolate,
                Tagged::from_tagged(obj),
                DirectHandle::from_handle_internalized_string(self.isolate.factory().value_of_string()),
            ) != builtin::NumberPrototypeValueOf
            {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            if is_smi_object(raw.base) {
                self.serialize_smi(cast::<Smi, JSAny, _, _>(raw));
                return FastJsonStringifierResult::SUCCESS;
            }
            // DCHECK(IsHeapNumber(raw));
            self.serialize_double(cast::<HeapNumber, JSAny, _, Tagged<HeapNumber>>(raw).value());
            return FastJsonStringifierResult::SUCCESS;
        } else if is_boolean(raw.base) {
            if is_true_object(raw.base) {
                self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"true\0")));
            } else {
                self.append_c_string_literal::<6>(Ptr::new(rt::literal(b"false\0")));
            }
            return FastJsonStringifierResult::SUCCESS;
        } else if heap_object::is_bigint(raw.base) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn pop_and_resume_js_object<const FAST_ITERABLE_STATE: u8>(
        &self,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult
    where
        Self: ResumeJsObject<FAST_ITERABLE_STATE>,
    {
        let record = self.stack.back_mut();
        // DCHECK_EQ(record.type(), ContinuationRecord::TypeForObjectResume(fast_iterable_state));
        let obj = record.js_object();
        let descriptor_idx = record.object_descriptor_idx();
        let nof_descriptors = record.object_nof_descriptors();
        let in_object_properties = record.object_in_object_properties();
        let in_object_properties_start = record.object_in_object_properties_start();
        let descriptors = record.object_descriptors();
        self.stack.pop_back(1);
        <Self as ResumeJsObject<FAST_ITERABLE_STATE>>::resume_js_object(
            self,
            obj,
            descriptor_idx,
            nof_descriptors,
            in_object_properties,
            in_object_properties_start,
            descriptors,
            true,
            no_gc,
        )
    }

    #[inline(always)]
    pub unsafe fn can_fast_serialize_js_array(&self, array: Tagged<JSArray>, kind: ElementsKind) -> bool {
        can_fast_serialize_js_array_fast_path(array, self.initial_jsarray_proto, self.isolate)
            && is_fast_elements_kind(kind)
            && (!is_holey_elements_kind(kind) || Protectors::is_no_elements_intact(self.isolate))
    }

    #[inline(never)]
    pub unsafe fn handle_interrupt(&self) -> FastJsonStringifierResult {
        let interrupt_check = StackLimitCheck::new(self.isolate);
        // A TerminationException can actually trigger a GC when allocating the
        // message object. We don't touch any of the heap objects after we
        // encountered an exception, so this is fine.
        if interrupt_check.interrupt_requested(InterruptLevel::AnyEffect)
            && is_exception_hole_object(self.isolate.stack_guard().handle_interrupts(InterruptLevel::NoGC))
        {
            return FastJsonStringifierResult::EXCEPTION;
        }
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(never)]
    pub unsafe fn handle_interrupt_and_check_cycle(&self) -> FastJsonStringifierResult {
        let result = self.handle_interrupt();
        if !matches!(result, FastJsonStringifierResult::SUCCESS) {
            return result;
        }
        if self.check_cycle() {
            // TODO(pthier): Construct exception message on fast-path and avoid falling
            // back to slow path just to handle the exception.
            return FastJsonStringifierResult::SLOW_PATH;
        }
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(never)]
    pub unsafe fn check_cycle(&self) -> bool {
        rt::scoped!(UnorderedSetUsize, set = UnorderedSetUsize::new());
        let mut i: u32 = 0;
        while (i as usize) < self.stack.size() {
            'next: {
                let rec = *self.stack.index_mut(i as usize);
                if matches!(rec.type_(), ContinuationRecordType::ObjectKey)
                    || matches!(rec.type_(), ContinuationRecordType::SimpleObject)
                {
                    break 'next;
                }
                let obj = rec.object().base;
                if ne_hash_const_iterator(set.find_mut(Ptr::to(&mut obj.ptr())), set.end_mut()) {
                    return true;
                }
                set.insert(Ptr::to(&mut obj.ptr()));
            }
            i = i.wrapping_add(1);
        }
        false
    }

    /// Writes the escape sequence for the first of {chars}. Returns the number of
    /// characters that it stands for.
    #[inline(always)]
    pub unsafe fn write_escaped_char(cursor: Ptr<Ptr<Char>>, chars: Ptr<u8>, length: usize) -> usize
    where
        Ptr<i8>: CopyN<Ptr<Char>, ()>,
    {
        let c = *chars.add(0);
        let _cmp = cmp_lt_impl(c, 0x60);
        rt::check!(_cmp, v8_fatal, c"c < 0x60");
        // An entry is as long as the capacity for a character, so all of it can be
        // copied.
        let escape = (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize);
        // DCHECK_EQ(JSON_ESCAPE_TABLE_ENTRY_SIZE, max_escaped_string_length(1));
        <Ptr<i8> as CopyN<Ptr<Char>, ()>>::copy_n(escape, JSON_ESCAPE_TABLE_ENTRY_SIZE, *cursor);
        // DCHECK_EQ(escape[0], '\\');
        *cursor.m() = (*cursor).offset(if *escape.add(1) as u8 == b'u' { 6i32 } else { 2i32 } as isize);
        1
    }
}

impl FastJsonStringifier<u16> {
    pub const IS_ONE_BYTE: bool = size_of::<u16>() == size_of::<u8>();

    #[inline(always)]
    pub unsafe fn set_index_of_last_record(&self, is_object: bool, index: i32) {
        if is_object {
            self.stack.back_mut().set_object_descriptor_idx(index as u16);
        } else {
            self.stack.back_mut().set_array_index(index as u32);
        }
    }

    /// Writes a string value at {cursor} and advances it. Returns false if there
    /// is no space for it.
    #[inline(always)]
    pub unsafe fn write_flat_string_seq_one_byte_string(
        &self,
        cursor: Ptr<Ptr<u16>>,
        string: Tagged<SeqOneByteString>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> bool {
        let length = string.length() as usize;
        // 2x double quote
        if !self.buffer.ensure_capacity_at(cursor, max_escaped_string_length(length).wrapping_add(2)) {
            return false;
        }
        Self::write_quoted_string(cursor, string.get_chars(*no_gc), length, *no_gc);
        true
    }

    #[inline(always)]
    pub unsafe fn write_flat_string_seq_two_byte_string(
        &self,
        cursor: Ptr<Ptr<u16>>,
        string: Tagged<SeqTwoByteString>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> bool {
        let length = string.length() as usize;
        // 2x double quote
        if !self.buffer.ensure_capacity_at(cursor, max_escaped_string_length(length).wrapping_add(2)) {
            return false;
        }
        Self::write_quoted_string(cursor, string.get_chars(*no_gc), length, *no_gc);
        true
    }

    /// Smis, true, false, null, and the brackets of an empty object or array.
    pub const MAX_SHORT_VALUE_LENGTH: u32 = MAX_SMI_LENGTH;

    #[inline(always)]
    pub unsafe fn write_smi(cursor: Ptr<Ptr<u16>>, object: TaggedSmi) {
        let value = object.value();
        if is_in_range(value, 0, 9) {
            let v = *cursor;
            *cursor.m() = v.add(1);
            *v.m() = (b'0' as i32).wrapping_add(value) as u16;
            return;
        }
        Self::write_number::<11>(cursor, move |buffer: Vector<i8>| int_to_string_view(value, buffer));
    }

    pub unsafe fn serialize_object_key(
        &self,
        key: Tagged<String>,
        comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierObjectKeyResult {
        // This is slightly faster than the switch over instance types.
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        let map = key.map();
        if map.base.base.eq(roots.internalized_one_byte_string_map().base.base.base) {
            return self.serialize_object_key_as_seq_one_byte_string(key, comma, no_gc);
        } else if map.base.base.eq(roots.external_internalized_one_byte_string_map().base.base.base)
            || map.base.base.eq(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
        {
            return self.serialize_object_key_as(key, comma, no_gc);
        } else if map.base.base.eq(roots.internalized_two_byte_string_map().base.base.base) {
            return self.serialize_object_key_as_seq_two_byte_string(key, comma, no_gc);
        } else if map.base.base.eq(roots.external_internalized_two_byte_string_map().base.base.base)
            || map.base.base.eq(roots.uncached_external_internalized_two_byte_string_map().base.base.base)
        {
            return self.serialize_object_key_as_external_two_byte_string(key, comma, no_gc);
        }
        unreachable!()
    }

    pub unsafe fn serialize_object_key_as_external_two_byte_string(
        &self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = cast::<ExternalTwoByteString, String, _, Tagged<ExternalTwoByteString>>(obj);
        let chars = string.get_chars();
        let length = string.length();
        if !self.ensure_capacity(max_escaped_string_length(length as usize).wrapping_add(KEY_EXTRA_LENGTH as usize)) {
            return FastJsonStringifierObjectKeyResult::SlowPath;
        }
        self.separator_unchecked(comma);
        let needs_escaping = self.append_quoted_string::<true, _>(chars, length as usize, *no_gc);
        // DCHECK_IMPLIES(needs_escaping, !is_fast_key(obj, no_gc));
        if size_of::<u16>() == 1 && !needs_escaping {
            FastJsonStringifierObjectKeyResult::Success
        } else {
            FastJsonStringifierObjectKeyResult::SlowKey
        }
    }

    pub unsafe fn serialize_object_key_as_seq_two_byte_string(
        &self,
        obj: Tagged<String>,
        comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierObjectKeyResult {
        let string = cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>(obj);
        let chars = string.get_chars(*no_gc);
        let length = string.length();
        if !self.ensure_capacity(max_escaped_string_length(length as usize).wrapping_add(KEY_EXTRA_LENGTH as usize)) {
            return FastJsonStringifierObjectKeyResult::SlowPath;
        }
        self.separator_unchecked(comma);
        let needs_escaping = self.append_quoted_string::<true, _>(chars, length as usize, *no_gc);
        // DCHECK_IMPLIES(needs_escaping, !is_fast_key(obj, no_gc));
        if size_of::<u16>() == 1 && !needs_escaping {
            FastJsonStringifierObjectKeyResult::Success
        } else {
            FastJsonStringifierObjectKeyResult::SlowKey
        }
    }

    /// Writes an optional comma, a key that needs no escaping between double
    /// quotes, and a colon.
    #[inline(always)]
    pub unsafe fn write_simple_key(cursor: Ptr<Ptr<u16>>, chars: Ptr<u8>, length: usize, comma: bool) {
        *(*cursor).m() = b',' as u16;
        *cursor.m() = (*cursor).offset(if comma { 1i32 } else { 0i32 } as isize);
        let v = *cursor;
        *cursor.m() = v.add(1);
        *v.m() = b'"' as u16;
        copy_short_string_u16(*cursor, chars, length);
        *cursor.m() = (*cursor).add(length);
        let v_2 = *cursor;
        *cursor.m() = v_2.add(1);
        *v_2.m() = b'"' as u16;
        let v_3 = *cursor;
        *cursor.m() = v_3.add(1);
        *v_3.m() = b':' as u16;
    }

    #[inline(always)]
    pub unsafe fn serialize_string(
        &self,
        obj: TaggedHeapObject,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        let string = cast::<ExternalTwoByteString, HeapObject, _, Tagged<ExternalTwoByteString>>(obj);
        let chars = string.get_chars();
        let length = string.length();
        // 2x double quote
        let max_length = max_escaped_string_length(length as usize).wrapping_add(2);
        if !self.ensure_capacity(max_length) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        self.append_quoted_string::<false, _>(chars, length as usize, *no_gc);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn serialize_string_seq_two_byte_string(
        &self,
        obj: TaggedHeapObject,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        let string = cast::<SeqTwoByteString, HeapObject, _, Tagged<SeqTwoByteString>>(obj);
        let chars = string.get_chars(*no_gc);
        let length = string.length();
        // 2x double quote
        let max_length = max_escaped_string_length(length as usize).wrapping_add(2);
        if !self.ensure_capacity(max_length) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        self.append_quoted_string::<false, _>(chars, length as usize, *no_gc);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(never)]
    pub unsafe fn serialize_indirect_string(
        &self,
        string: Tagged<String>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        // The slow path flattens strings, which pays for long ones that are
        // serialized again. Short ones aren't worth leaving the fast path.
        // DCHECK(is_cons_string(string) || is_sliced_string(string));
        let length = string.length();
        // 2x double quote
        let max_length = max_escaped_string_length(length as usize).wrapping_add(2);
        if !self.ensure_capacity(max_length) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        rt::local!(FlatContent, mut content = string.get_flat_content(no_gc));
        if content.is_flat() {
            if content.is_one_byte() {
                self.append_quoted_string::<false, _>(content.to_one_byte_vector().begin(), length as usize, *no_gc);
            } else {
                self.append_quoted_string::<false, _>(content.to_uc16_vector().begin(), length as usize, *no_gc);
            }
            return FastJsonStringifierResult::SUCCESS;
        }
        if length > MAX_ROPE_LENGTH {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        // Collect the characters at the end of the ensured capacity, where even the
        // longest escapes don't overtake them.
        let flat = self.buffer.cursor().add(max_length).offset((length as isize).wrapping_neg());
        String::write_to_flat(string, flat, 0, length);
        self.append_quoted_string::<false, _>(flat, length as usize, *no_gc);
        FastJsonStringifierResult::SUCCESS
    }

    pub unsafe fn try_serialize_simple_object(
        &self,
        object: TaggedUnion<JSAny, TaggedObject>,
    ) -> FastJsonStringifierResult {
        let no_gc = DisallowGarbageCollection::new();
        // GCMole doesn't handle NoGC interrupts correctly.
        if is_smi_object(object.base) {
            self.serialize_smi(cast::<Smi, JSAny, _, _>(object));
            return FastJsonStringifierResult::SUCCESS;
        }
        let obj = cast::<HeapObject, JSAny, _, TaggedHeapObject>(object);
        let map = obj.map();
        let instance_type = map.instance_type();
        match instance_type {
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::SEQ_ONE_BYTE_STRING_TYPE => {
                self.serialize_string_seq_one_byte_string(obj, no_gc.p())
            }
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                self.serialize_string_external_one_byte_string(obj, no_gc.p())
            }
            instance_types::THIN_ONE_BYTE_STRING_TYPE => {
                let actual =
                    <Tagged<String>>::from_tagged(cast::<ThinString, HeapObject, _, Tagged<ThinString>>(obj).actual());
                if is_external_string_heap_object(actual.base) {
                    self.serialize_string_external_one_byte_string(actual.base, no_gc.p())
                } else {
                    self.serialize_string_seq_one_byte_string(actual.base, no_gc.p())
                }
            }
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE | instance_types::SEQ_TWO_BYTE_STRING_TYPE => {
                self.serialize_string_seq_two_byte_string(obj, no_gc.p())
            }
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => self.serialize_string(obj, no_gc.p()),
            instance_types::THIN_TWO_BYTE_STRING_TYPE => {
                let actual =
                    <Tagged<String>>::from_tagged(cast::<ThinString, HeapObject, _, Tagged<ThinString>>(obj).actual());
                if is_external_string_heap_object(actual.base) {
                    self.serialize_string(actual.base, no_gc.p())
                } else {
                    self.serialize_string_seq_two_byte_string(actual.base, no_gc.p())
                }
            }
            instance_types::SLICED_ONE_BYTE_STRING_TYPE | instance_types::CONS_ONE_BYTE_STRING_TYPE => {
                self.serialize_indirect_string(cast::<String, HeapObject, _, _>(obj), no_gc.p())
            }
            instance_types::SLICED_TWO_BYTE_STRING_TYPE | instance_types::CONS_TWO_BYTE_STRING_TYPE => {
                self.serialize_indirect_string(cast::<String, HeapObject, _, _>(obj), no_gc.p())
            }
            instance_types::HEAP_NUMBER_TYPE => {
                self.serialize_double(cast::<HeapNumber, HeapObject, _, Tagged<HeapNumber>>(obj).value());
                FastJsonStringifierResult::SUCCESS
            }
            instance_types::ODDBALL_TYPE => match cast::<Oddball, HeapObject, _, Tagged<Oddball>>(obj).kind() {
                Oddball::FALSE => {
                    self.append_c_string_literal::<6>(Ptr::new(rt::literal(b"false\0")));
                    FastJsonStringifierResult::SUCCESS
                }
                Oddball::TRUE => {
                    self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"true\0")));
                    FastJsonStringifierResult::SUCCESS
                }
                Oddball::NULL => {
                    self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                    FastJsonStringifierResult::SUCCESS
                }
                _ => FastJsonStringifierResult::UNDEFINED,
            },
            instance_types::SYMBOL_TYPE => FastJsonStringifierResult::UNDEFINED,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                self.serialize_js_primitive_wrapper(cast::<JSPrimitiveWrapper, HeapObject, _, _>(obj), no_gc.p())
            }
            instance_types::JS_OBJECT_TYPE => FastJsonStringifierResult::JS_OBJECT,
            instance_types::JS_ARRAY_TYPE => FastJsonStringifierResult::JS_ARRAY,
            _ => FastJsonStringifierResult::SLOW_PATH,
        }
    }

    #[inline(always)]
    pub unsafe fn serialize_js_object(
        &self,
        obj: Tagged<JSObject>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        let map = obj.map();
        if !can_fast_serialize_js_object_fast_path(obj, self.initial_jsobject_proto, map, self.isolate) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        self.append_character(b'{' as i8);
        let nof_descriptors = map.number_of_own_descriptors() as u16;
        let in_object_properties = map.get_in_object_properties() as u8;
        let in_object_properties_start = map.get_in_object_properties_start_in_words();
        let descriptors = map.instance_descriptors();
        match descriptors.fast_iterable() {
            FastIterableState::JsonFast => {
                self.push_record_for_fast_object(obj, map);
                self.serialize_fast_containers(false, no_gc)
            }
            FastIterableState::Unknown => self.resume_js_object_unknown(
                obj,
                0,
                nof_descriptors,
                in_object_properties,
                in_object_properties_start,
                descriptors,
                false,
                no_gc,
            ),
            FastIterableState::JsonSlow => self.resume_js_object_json_slow(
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

    /// Serializes the object or array of the last record in {stack}, and all that
    /// is in and around it. Stops with JS_OBJECT or JS_ARRAY at one that it leaves
    /// to others, and with SUCCESS if everything is done or the last record is of
    /// such an object. {comma} is whether a value has been written already.
    /// Almost all of the time is spent here. So this is a single loop with few
    /// variables, and all of them, above all the cursor, stay in registers.
    #[inline(never)]
    pub unsafe fn serialize_fast_containers(
        &self,
        mut comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        // GCMole doesn't handle NoGC interrupts correctly.
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        let mut cursor = self.buffer.cursor();
        while !self.stack.empty() {
            self.m().interrupt_budget = self.interrupt_budget.wrapping_sub(1);
            if self.interrupt_budget == 0 {
                let mut result = self.handle_interrupt_and_check_cycle();
                if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                    return result;
                }
                self.m().interrupt_budget = GLOBAL_INTERRUPT_BUDGET;
            }
            // The values from {index} to {end} are next. They are in {storage}, where
            // the one with the index 0 would be at {offset}.
            let record = self.stack.back_mut();
            let is_object = matches!(record.type_(), ContinuationRecordType::ObjectResume_FastIterable);
            if !is_object && !matches!(record.type_(), ContinuationRecordType::ArrayResume) {
                break;
            }
            let mut descriptors = <Tagged<DescriptorArray>>::new();
            let storage: TaggedHeapObject;
            let offset: i32;
            let mut index: i32;
            let mut end: i32;
            let is_last_part: bool;
            if is_object {
                let in_object_properties = record.object_in_object_properties() as i32;
                descriptors = record.object_descriptors();
                index = record.object_descriptor_idx() as i32;
                end = record.object_nof_descriptors() as i32;
                if index < in_object_properties {
                    storage = record.js_object().base;
                    offset = record.object_in_object_properties_start() as i32 * TAGGED_SIZE;
                    is_last_part = end <= in_object_properties;
                    if !is_last_part {
                        end = in_object_properties;
                    }
                } else {
                    storage = record.js_object().property_array().base;
                    offset = PropertyArray::offset_of_element_at(0).wrapping_sub(in_object_properties * TAGGED_SIZE);
                    is_last_part = true;
                }
            } else {
                storage = record.array_elements().base;
                offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0);
                index = record.array_index() as i32;
                end = record.array_length() as i32;
                let max_part_length = ARRAY_INTERRUPT_LENGTH as i32;
                is_last_part = end.wrapping_sub(index) <= max_part_length;
                if !is_last_part {
                    end = index.wrapping_add(max_part_length);
                }
            }
            let mut is_nested = false;
            'outer: while index < end {
                'next: {
                    let value = <TaggedField<JSAny>>::relaxed_load::<TaggedUnion<JSAny, TaggedObject>>(
                        storage,
                        offset.wrapping_add(index.wrapping_mul(TAGGED_SIZE)),
                    );
                    // optional comma
                    let mut max_length = (Self::MAX_SHORT_VALUE_LENGTH + 1) as usize;
                    let mut key_chars: Ptr<u8> = Ptr::null();
                    let mut key_length: usize = 0;
                    if is_object {
                        let key = cast::<String, Name, _, Tagged<String>>(
                            descriptors.get_key(InternalIndex::new(index as usize)),
                        );
                        // DCHECK(is_fast_key(key, no_gc));
                        if key.map().base.base.eq(roots.internalized_one_byte_string_map().base.base.base) {
                            key_chars =
                                cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(key).get_chars(*no_gc);
                        } else {
                            key_chars = cast::<ExternalOneByteString, String, _, Tagged<ExternalOneByteString>>(key)
                                .get_chars();
                        }
                        key_length = key.length() as usize;
                        max_length = key_length
                            .wrapping_add(KEY_EXTRA_LENGTH as usize)
                            .wrapping_add(Self::MAX_SHORT_VALUE_LENGTH as usize);
                    }
                    if !self.buffer.ensure_capacity_at(cursor.p(), max_length) {
                        return FastJsonStringifierResult::SLOW_PATH;
                    }
                    let start = cursor;
                    if is_object {
                        Self::write_simple_key(cursor.p(), key_chars, key_length, comma);
                    } else {
                        *cursor.m() = b',' as u16;
                        cursor = cursor.offset(if comma { 1i32 } else { 0i32 } as isize);
                    }
                    if is_smi_object(value.base) {
                        Self::write_smi(cursor.p(), cast::<Smi, JSAny, _, _>(value));
                        comma = true;
                        break 'next;
                    }
                    let object = cast::<HeapObject, JSAny, _, TaggedHeapObject>(value);
                    let instance_type = object.map().instance_type();
                    let mut result = FastJsonStringifierResult::SUCCESS;
                    if is_seq_one_byte_string(instance_type) {
                        if !self.write_flat_string_seq_one_byte_string(
                            cursor.p(),
                            cast::<SeqOneByteString, HeapObject, _, _>(object),
                            no_gc,
                        ) {
                            return FastJsonStringifierResult::SLOW_PATH;
                        }
                    } else if !Self::IS_ONE_BYTE && is_seq_two_byte_string(instance_type) {
                        if !self.write_flat_string_seq_two_byte_string(
                            cursor.p(),
                            cast::<SeqTwoByteString, HeapObject, _, _>(object),
                            no_gc,
                        ) {
                            return FastJsonStringifierResult::SLOW_PATH;
                        }
                    } else if instance_type == instance_types::SLICED_ONE_BYTE_STRING_TYPE
                        || instance_type == instance_types::CONS_ONE_BYTE_STRING_TYPE
                        || (!Self::IS_ONE_BYTE
                            && (instance_type == instance_types::SLICED_TWO_BYTE_STRING_TYPE
                                || instance_type == instance_types::CONS_TWO_BYTE_STRING_TYPE))
                    {
                        self.buffer.set_cursor(cursor);
                        result = self.serialize_indirect_string(cast::<String, HeapObject, _, _>(object), no_gc);
                        cursor = self.buffer.cursor();
                    } else if instance_type == instance_types::JS_OBJECT_TYPE {
                        let js_object = cast::<JSObject, HeapObject, _, Tagged<JSObject>>(object);
                        let map = js_object.map();
                        if can_fast_serialize_js_object_fast_path(
                            js_object,
                            self.initial_jsobject_proto,
                            map,
                            self.isolate,
                        ) && matches!(map.instance_descriptors().fast_iterable(), FastIterableState::JsonFast)
                        {
                            let v = cursor;
                            cursor = v.add(1);
                            *v.m() = b'{' as u16;
                            if map.number_of_own_descriptors() == 0 {
                                let v_2 = cursor;
                                cursor = v_2.add(1);
                                *v_2.m() = b'}' as u16;
                            } else {
                                self.set_index_of_last_record(is_object, index + 1);
                                self.push_record_for_fast_object(js_object, map);
                                is_nested = true;
                                break 'outer;
                            }
                        } else {
                            result = FastJsonStringifierResult::JS_OBJECT;
                        }
                    } else if instance_type == instance_types::JS_ARRAY_TYPE {
                        let js_array = cast::<JSArray, HeapObject, _, Tagged<JSArray>>(object);
                        let kind = js_array.map().elements_kind();
                        if !self.can_fast_serialize_js_array(js_array, kind) {
                            return FastJsonStringifierResult::SLOW_PATH;
                        }
                        let length = cast::<Smi, Number, _, TaggedSmi>(js_array.length()).value() as u32;
                        if length == 0 {
                            Self::write_literal::<3>(cursor.p(), Ptr::new(rt::literal(b"[]\0")));
                        } else if is_object_elements_kind(kind) {
                            let v = cursor;
                            cursor = v.add(1);
                            *v.m() = b'[' as u16;
                            self.set_index_of_last_record(is_object, index + 1);
                            self.push_record_fixed_array_base(
                                ContinuationRecordType::ArrayResume,
                                js_array.elements(),
                                0,
                                length,
                            );
                            is_nested = true;
                            break 'outer;
                        } else {
                            self.buffer.set_cursor(cursor);
                            result = self.serialize_numbers(js_array.elements(), kind, length);
                            cursor = self.buffer.cursor();
                        }
                    } else if instance_type == instance_types::HEAP_NUMBER_TYPE {
                        self.buffer.set_cursor(cursor);
                        self.serialize_double(cast::<HeapNumber, HeapObject, _, Tagged<HeapNumber>>(object).value());
                        cursor = self.buffer.cursor();
                    } else if is_true(object) {
                        Self::write_literal::<5>(cursor.p(), Ptr::new(rt::literal(b"true\0")));
                    } else if is_false(object) {
                        Self::write_literal::<6>(cursor.p(), Ptr::new(rt::literal(b"false\0")));
                    } else if is_undefined(object) || instance_type == instance_types::SYMBOL_TYPE {
                        // Such a property is left out.
                        if is_object {
                            cursor = start;
                            break 'next;
                        }
                        Self::write_literal::<5>(cursor.p(), Ptr::new(rt::literal(b"null\0")));
                    } else if is_null(object) || is_the_hole_tagged(object) {
                        // DCHECK_IMPLIES(is_the_hole(object), !is_object);
                        Self::write_literal::<5>(cursor.p(), Ptr::new(rt::literal(b"null\0")));
                    } else {
                        self.buffer.set_cursor(cursor);
                        result = self.try_serialize_simple_object(value);
                        cursor = self.buffer.cursor();
                        // DCHECK_NE(result, UNDEFINED);
                    }
                    if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                        self.set_index_of_last_record(is_object, index + 1);
                        self.buffer.set_cursor(cursor);
                        if matches!(result, FastJsonStringifierResult::CHANGE_ENCODING) {
                            // DCHECK(is_one_byte);
                            self.stack.push_back(ContinuationRecord::for_simple_object(value));
                        } else {
                            self.m().next = value;
                        }
                        return result;
                    }
                    comma = true;
                }
                index += 1;
            }
            if is_nested {
                comma = false;
                continue;
            }
            if !is_last_part {
                self.set_index_of_last_record(is_object, end);
                if !is_object {
                    let mut result = self.handle_interrupt();
                    if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                        return result;
                    }
                }
                continue;
            }
            if !self.buffer.ensure_capacity_at(cursor.p(), 1) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            let v = cursor;
            cursor = v.add(1);
            *v.m() = if is_object { b'}' as i8 } else { b']' as i8 } as u16;
            self.stack.pop_back(1);
            comma = true;
        }
        self.buffer.set_cursor(cursor);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn resume_js_object_json_slow(
        &self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        mut comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        let range = InternalIndexRange::with_max(start_descriptor_idx as usize, nof_descriptors as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                // DCHECK_LE(i.as_uint32(), MAX_NUMBER_OF_DESCRIPTORS);
                let descriptor_idx = i.as_uint32() as u16;
                let name = descriptors.get_key(i);
                if is_symbol_heap_object(name.base) {
                    break 'next;
                }
                let details = descriptors.get_details(i);
                if details.is_dont_enum() {
                    break 'next;
                }
                if !matches!(details.location(), PropertyLocation::Field) {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                // DCHECK_EQ(PropertyKind::Data, details.kind());
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = obj.property_array().base;
                    // DCHECK_LE(PropertyArray::offset_in_words_to_index(details.field_offset()),
                    //     obj->property_array()->length().value());
                }
                let offset = details.field_offset() as i32 * TAGGED_SIZE;
                let property = <TaggedField<JSAny>>::relaxed_load::<TaggedUnion<JSAny, TaggedObject>>(storage, offset);
                // DCHECK(is_internalized_string(name));
                let key_name = cast::<String, Name, _, Tagged<String>>(name);
                if is_undefined_object(property.base) || is_symbol(property.base) {
                    break 'next;
                }
                let key_result = self.serialize_object_key(key_name, comma, no_gc);
                if !matches!(key_result, FastJsonStringifierObjectKeyResult::Success) {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::SlowPath) {
                        return FastJsonStringifierResult::SLOW_PATH;
                    }
                    // DCHECK_NE(key_result, FastJsonStringifierObjectKeyResult::ChangeEncoding);
                }
                // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
                // serialize_js_primitive_wrapper for explanation.
                let result = self.try_serialize_simple_object(property);
                match result {
                    FastJsonStringifierResult::SUCCESS => {
                        comma = true;
                    }
                    FastJsonStringifierResult::UNDEFINED => {}
                    FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                        self.push_record(
                            ContinuationRecordType::ObjectResume_SlowIterable,
                            obj,
                            descriptor_idx.wrapping_add(1),
                            nof_descriptors,
                            in_object_properties,
                            in_object_properties_start,
                            descriptors,
                        );
                        self.m().next = property;
                        return result;
                    }
                    FastJsonStringifierResult::CHANGE_ENCODING => {
                        unreachable!();
                    }
                    FastJsonStringifierResult::SLOW_PATH | FastJsonStringifierResult::EXCEPTION => return result,
                }
            }
            begin.inc();
        }
        self.append_character(b'}' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn resume_js_object_unknown(
        &self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        mut comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        let range = InternalIndexRange::with_max(start_descriptor_idx as usize, nof_descriptors as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                // DCHECK_LE(i.as_uint32(), MAX_NUMBER_OF_DESCRIPTORS);
                let descriptor_idx = i.as_uint32() as u16;
                let name = descriptors.get_key(i);
                if is_symbol_heap_object(name.base) {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    break 'next;
                }
                let details = descriptors.get_details(i);
                if details.is_dont_enum() {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    break 'next;
                }
                if !matches!(details.location(), PropertyLocation::Field) {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                // DCHECK_EQ(PropertyKind::Data, details.kind());
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = obj.property_array().base;
                    // DCHECK_LE(PropertyArray::offset_in_words_to_index(details.field_offset()),
                    //     obj->property_array()->length().value());
                }
                let offset = details.field_offset() as i32 * TAGGED_SIZE;
                let property = <TaggedField<JSAny>>::relaxed_load::<TaggedUnion<JSAny, TaggedObject>>(storage, offset);
                // DCHECK(is_internalized_string(name));
                let key_name = cast::<String, Name, _, Tagged<String>>(name);
                if is_undefined_object(property.base) || is_symbol(property.base) {
                    // Even if we don't serialize the key, check if it is fast iterable to
                    // avoid false positives in DescriptorArray::fast_iterable.
                    if !is_fast_key(key_name, no_gc) {
                        descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    }
                    break 'next;
                }
                let key_result = self.serialize_object_key(key_name, comma, no_gc);
                if !matches!(key_result, FastJsonStringifierObjectKeyResult::Success) {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::SlowPath) {
                        return FastJsonStringifierResult::SLOW_PATH;
                    }
                    // DCHECK_NE(key_result, FastJsonStringifierObjectKeyResult::ChangeEncoding);
                }
                // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
                // serialize_js_primitive_wrapper for explanation.
                let result = self.try_serialize_simple_object(property);
                match result {
                    FastJsonStringifierResult::SUCCESS => {
                        comma = true;
                    }
                    FastJsonStringifierResult::UNDEFINED => {}
                    FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                        self.push_record(
                            ContinuationRecordType::ObjectResume_Uninitialized,
                            obj,
                            descriptor_idx.wrapping_add(1),
                            nof_descriptors,
                            in_object_properties,
                            in_object_properties_start,
                            descriptors,
                        );
                        self.m().next = property;
                        return result;
                    }
                    FastJsonStringifierResult::CHANGE_ENCODING => {
                        unreachable!();
                    }
                    FastJsonStringifierResult::SLOW_PATH | FastJsonStringifierResult::EXCEPTION => return result,
                }
            }
            begin.inc();
        }
        self.append_character(b'}' as i8);
        if nof_descriptors as i32 == descriptors.number_of_descriptors() as i32 {
            descriptors.set_fast_iterable_if(FastIterableState::JsonFast, FastIterableState::Unknown);
        }
        FastJsonStringifierResult::SUCCESS
    }

    pub unsafe fn serialize_js_array(
        &self,
        array: Tagged<JSArray>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        let kind = array.get_elements_kind();
        if !self.can_fast_serialize_js_array(array, kind) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        let length = cast::<Smi, Number, _, TaggedSmi>(array.length()).value() as u32;
        if length == 0 {
            self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"[]\0")));
            return FastJsonStringifierResult::SUCCESS;
        }
        if !is_object_elements_kind(kind) {
            return self.serialize_numbers(array.elements(), kind, length);
        }
        self.append_character(b'[' as i8);
        self.push_record_fixed_array_base(ContinuationRecordType::ArrayResume, array.elements(), 0, length);
        self.serialize_fast_containers(false, no_gc)
    }

    /// Serializes all of an array that isn't empty and has only numbers and holes.
    #[inline(never)]
    pub unsafe fn serialize_numbers(
        &self,
        elements: Tagged<FixedArrayBase>,
        kind: ElementsKind,
        length: u32,
    ) -> FastJsonStringifierResult {
        // DCHECK_LT(0, length);
        // GCMole doesn't handle NoGC interrupts correctly.
        self.append_character(b'[' as i8);
        let mut i: u32 = 0;
        loop {
            let end: u32 = if length.wrapping_sub(i) <= ARRAY_INTERRUPT_LENGTH {
                length
            } else {
                i.wrapping_add(ARRAY_INTERRUPT_LENGTH)
            };
            if is_double_elements_kind(kind) {
                let doubles = cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(elements);
                while i < end {
                    self.separator(i > 0);
                    if doubles.is_the_hole_isolate(self.isolate, i) {
                        self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                    } else {
                        self.serialize_double(doubles.get_scalar(i));
                    }
                    i += 1;
                }
            } else {
                let smis = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(elements);
                let mut cursor = self.buffer.cursor();
                while i < end {
                    // optional comma
                    self.buffer.ensure_capacity_at(cursor.p(), (1 + MAX_SMI_LENGTH) as usize);
                    // DCHECK(ok);  // Extending by so few characters will never fail.
                    *cursor.m() = b',' as u16;
                    cursor = cursor.offset(if i > 0 { 1i32 } else { 0i32 } as isize);
                    let value = smis.get(i);
                    if is_smi_object(value) {
                        Self::write_smi(cursor.p(), cast::<Smi, Object, _, _>(value));
                    } else {
                        // DCHECK(is_the_hole(value));
                        Self::write_literal::<5>(cursor.p(), Ptr::new(rt::literal(b"null\0")));
                    }
                    i += 1;
                }
                self.buffer.set_cursor(cursor);
            }
            if i == length {
                break;
            }
            let result = self.handle_interrupt();
            if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                return result;
            }
        }
        self.append_character(b']' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(never)]
    pub unsafe fn resume_from(
        &self,
        old_stringifier: Ptr<FastJsonStringifier<u8>>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        // DCHECK_EQ(result_length(), 0);
        // DCHECK(stack.empty());
        // DCHECK(!old_stringifier.stack.empty());
        self.m().initial_jsobject_proto = old_stringifier.initial_jsobject_proto;
        self.m().initial_jsarray_proto = old_stringifier.initial_jsarray_proto;
        self.stack.assign(old_stringifier.stack.p());
        if matches!(self.stack.back_mut().type_(), ContinuationRecordType::ObjectKey) {
            let cont = *self.stack.back_mut();
            self.stack.pop_back(1);
            // Serializing an object key caused an encoding change.
            let key_result = self.serialize_object_key(cont.object_key(), cont.object_key_comma(), no_gc);
            // DCHECK_NE(key_result, FastJsonStringifierObjectKeyResult::ChangeEncoding);
            if matches!(key_result, FastJsonStringifierObjectKeyResult::SlowPath) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            // Resuming due to encoding change of an object key guarantees that there
            // are at least two other objects on the stack (the value for that key, and
            // the continuation record for the object the key is a member of).
            // DCHECK_GE(stack.size(), 2);
            // Check that we have the object's continuation record.
            // DCHECK(ContinuationRecord::IsObjectResumeType(stack[stack.size() - 2].type()));
        }
        if matches!(self.stack.back_mut().type_(), ContinuationRecordType::SimpleObject) {
            let cont = *self.stack.back_mut();
            self.stack.pop_back(1);
            // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
            // serialize_js_primitive_wrapper for explanation.
            let result = self.try_serialize_simple_object(cont.simple_object());
            if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                // DCHECK_EQ(result, SLOW_PATH);
                return result;
            }
            // Early return if a top-level string triggered the encoding change.
            if self.stack.empty() {
                return result;
            }
        }
        // DCHECK(stack.back().type() != ContinuationRecord::SimpleObject && stack.back().type() !=
        //     ContinuationRecord::ObjectKey);
        self.serialize_object_fast_json_stringifier_result(FastJsonStringifierResult::SUCCESS, no_gc)
    }

    /// Goes on after {result}: with {next} if that was an object or an array, and
    /// with the last continuation record if everything up to here was serialized.
    pub unsafe fn serialize_object_fast_json_stringifier_result(
        &self,
        mut result: FastJsonStringifierResult,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        // GCMole doesn't handle NoGC interrupts correctly.
        loop {
            self.m().interrupt_budget = self.interrupt_budget.wrapping_sub(1);
            if self.interrupt_budget == 0 {
                let interrupt_result = self.handle_interrupt_and_check_cycle();
                if !matches!(interrupt_result, FastJsonStringifierResult::SUCCESS) {
                    return interrupt_result;
                }
                self.m().interrupt_budget = GLOBAL_INTERRUPT_BUDGET;
            }
            if matches!(result, FastJsonStringifierResult::JS_OBJECT) {
                result = self.serialize_js_object(cast::<JSObject, JSAny, _, _>(self.next), no_gc);
                continue;
            }
            if matches!(result, FastJsonStringifierResult::JS_ARRAY) {
                result = self.serialize_js_array(cast::<JSArray, JSAny, _, _>(self.next), no_gc);
                continue;
            }
            if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                return result;
            }
            if self.stack.empty() {
                return FastJsonStringifierResult::SUCCESS;
            }
            match self.stack.back_mut().type_() {
                ContinuationRecordType::Object => {
                    self.next.assign::<JSObject, _>(self.stack.back_mut().js_object());
                    self.stack.pop_back(1);
                    result = FastJsonStringifierResult::JS_OBJECT;
                }
                ContinuationRecordType::ObjectResume_Uninitialized => {
                    result = self.pop_and_resume_js_object::<{ FastIterableState::Unknown as u8 }>(no_gc);
                }
                ContinuationRecordType::ObjectResume_FastIterable | ContinuationRecordType::ArrayResume => {
                    result = self.serialize_fast_containers(true, no_gc);
                }
                ContinuationRecordType::ObjectResume_SlowIterable => {
                    result = self.pop_and_resume_js_object::<{ FastIterableState::JsonSlow as u8 }>(no_gc);
                }
                ContinuationRecordType::Array => {
                    self.next.assign::<JSArray, _>(self.stack.back_mut().js_array());
                    self.stack.pop_back(1);
                    result = FastJsonStringifierResult::JS_ARRAY;
                }
                _ => {
                    unreachable!();
                }
            }
        }
    }

    #[inline(always)]
    pub unsafe fn write_escaped_char_u16(cursor: Ptr<Ptr<u16>>, chars: Ptr<u16>, length: usize) -> usize {
        let c = *chars.add(0);
        if is_in_range_2(c, 0xD800, 0xDFFF) {
            if c <= 0xDBFF && length > 1 {
                let next = *chars.add(1);
                if is_in_range_2(next, 0xDC00, 0xDFFF) {
                    // The current and next characters form a surrogate pair.
                    let v = *cursor;
                    *cursor.m() = v.add(1);
                    *v.m() = c;
                    let v_2 = *cursor;
                    *cursor.m() = v_2.add(1);
                    *v_2.m() = next;
                    return 2;
                }
            }
            // Lone surrogate.
            rt::local!(double_to_radix_chars, [i8; DOUBLE_TO_RADIX_MAX_CHARS as usize]);
            let hex = double_to_radix_string_view(c as f64, 16, array_vector(double_to_radix_chars));
            let v = *cursor;
            *cursor.m() = v.add(1);
            *v.m() = 92;
            let v_2 = *cursor;
            *cursor.m() = v_2.add(1);
            *v_2.m() = b'u' as u16;
            copy_chars_i8_u16((*cursor).raw(), hex.data().raw(), hex.length());
            *cursor.m() = (*cursor).add(hex.length());
            return 1;
        }
        let _cmp = cmp_lt_impl(c, 0x60);
        rt::check!(_cmp, v8_fatal, c"c < 0x60");
        // An entry is as long as the capacity for a character, so all of it can be
        // copied.
        let escape = (*JSON_ESCAPE_TABLE.p()).offset((c as i32 * JSON_ESCAPE_TABLE_ENTRY_SIZE) as isize);
        // DCHECK_EQ(JSON_ESCAPE_TABLE_ENTRY_SIZE, max_escaped_string_length(1));
        copy_n_i32(escape, JSON_ESCAPE_TABLE_ENTRY_SIZE, *cursor);
        // DCHECK_EQ(escape[0], '\\');
        *cursor.m() = (*cursor).offset(if *escape.add(1) as u8 == b'u' { 6i32 } else { 2i32 } as isize);
        1
    }
}

impl FastJsonStringifier<u8> {
    pub unsafe fn push_record_for_fast_object_raw(p0: *mut Self, p1: Tagged<JSObject>, p2: Tagged<Map>) {
        (*p0).push_record_for_fast_object(p1, p2)
    }

    pub unsafe fn serialize_double_raw(p0: *mut Self, p1: f64) { (*p0).serialize_double(p1) }

    #[inline(always)]
    pub unsafe fn write_smi(cursor: Ptr<Ptr<u8>>, object: TaggedSmi) {
        let value = object.value();
        if is_in_range(value, 0, 9) {
            let v = *cursor;
            *cursor.m() = v.add(1);
            *v.m() = (b'0' as i32).wrapping_add(value) as u8;
            return;
        }
        Self::write_number::<11>(cursor, move |buffer: Vector<i8>| int_to_string_view(value, buffer));
    }

    pub unsafe fn serialize_object_key(
        &self,
        key: Tagged<String>,
        comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierObjectKeyResult {
        // This is slightly faster than the switch over instance types.
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        let map = key.map();
        if map.base.base.eq(roots.internalized_one_byte_string_map().base.base.base) {
            self.serialize_object_key_as_seq_one_byte_string(key, comma, no_gc)
        } else if map.base.base.eq(roots.external_internalized_one_byte_string_map().base.base.base)
            || map.base.base.eq(roots.uncached_external_internalized_one_byte_string_map().base.base.base)
        {
            self.serialize_object_key_as(key, comma, no_gc)
        } else {
            FastJsonStringifierObjectKeyResult::ChangeEncoding
        }
    }

    #[inline(always)]
    pub unsafe fn write_simple_key(cursor: Ptr<Ptr<u8>>, chars: Ptr<u8>, length: usize, comma: bool) {
        *(*cursor).m() = b',';
        *cursor.m() = (*cursor).offset(if comma { 1i32 } else { 0i32 } as isize);
        let v = *cursor;
        *cursor.m() = v.add(1);
        *v.m() = b'"';
        copy_short_string_u8(*cursor, chars, length);
        *cursor.m() = (*cursor).add(length);
        let v_2 = *cursor;
        *cursor.m() = v_2.add(1);
        *v_2.m() = b'"';
        let v_3 = *cursor;
        *cursor.m() = v_3.add(1);
        *v_3.m() = b':';
    }

    pub unsafe fn write_simple_key_raw(p0: *mut *mut u8, p1: *const u8, p2: usize, p3: bool) {
        Self::write_simple_key(Ptr::new(p0 as *mut Ptr<u8>), Ptr::new(p1), p2, p3)
    }

    #[inline(never)]
    pub unsafe fn serialize_indirect_string(
        &self,
        string: Tagged<String>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        // The slow path flattens strings, which pays for long ones that are
        // serialized again. Short ones aren't worth leaving the fast path.
        // DCHECK(is_cons_string(string) || is_sliced_string(string));
        let length = string.length();
        // 2x double quote
        let max_length = max_escaped_string_length(length as usize).wrapping_add(2);
        if !self.ensure_capacity(max_length) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        rt::local!(FlatContent, mut content = string.get_flat_content(no_gc));
        if content.is_flat() {
            if content.is_one_byte() {
                self.append_quoted_string::<false, _>(content.to_one_byte_vector().begin(), length as usize, *no_gc);
            } else {
                // A one-byte string is never flattened to a two-byte string.
                unreachable!();
            }
            return FastJsonStringifierResult::SUCCESS;
        }
        if length > MAX_ROPE_LENGTH {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        // Collect the characters at the end of the ensured capacity, where even the
        // longest escapes don't overtake them.
        let flat = self.buffer.cursor().add(max_length).offset((length as isize).wrapping_neg());
        String::write_to_flat(string, flat, 0, length);
        self.append_quoted_string::<false, _>(flat, length as usize, *no_gc);
        FastJsonStringifierResult::SUCCESS
    }

    pub unsafe fn try_serialize_simple_object(
        &self,
        object: TaggedUnion<JSAny, TaggedObject>,
    ) -> FastJsonStringifierResult {
        let no_gc = DisallowGarbageCollection::new();
        // GCMole doesn't handle NoGC interrupts correctly.
        if is_smi_object(object.base) {
            self.serialize_smi(cast::<Smi, JSAny, _, _>(object));
            return FastJsonStringifierResult::SUCCESS;
        }
        let obj = cast::<HeapObject, JSAny, _, TaggedHeapObject>(object);
        let map = obj.map();
        let instance_type = map.instance_type();
        match instance_type {
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE | instance_types::SEQ_ONE_BYTE_STRING_TYPE => {
                self.serialize_string_seq_one_byte_string(obj, no_gc.p())
            }
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE => {
                self.serialize_string_external_one_byte_string(obj, no_gc.p())
            }
            instance_types::THIN_ONE_BYTE_STRING_TYPE => {
                let actual =
                    <Tagged<String>>::from_tagged(cast::<ThinString, HeapObject, _, Tagged<ThinString>>(obj).actual());
                if is_external_string_heap_object(actual.base) {
                    self.serialize_string_external_one_byte_string(actual.base, no_gc.p())
                } else {
                    self.serialize_string_seq_one_byte_string(actual.base, no_gc.p())
                }
            }
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE | instance_types::SEQ_TWO_BYTE_STRING_TYPE => {
                self.serialize_string(obj, no_gc)
            }
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE => self.serialize_string(obj, no_gc),
            instance_types::THIN_TWO_BYTE_STRING_TYPE => FastJsonStringifierResult::CHANGE_ENCODING,
            instance_types::SLICED_ONE_BYTE_STRING_TYPE | instance_types::CONS_ONE_BYTE_STRING_TYPE => {
                self.serialize_indirect_string(cast::<String, HeapObject, _, _>(obj), no_gc.p())
            }
            instance_types::SLICED_TWO_BYTE_STRING_TYPE | instance_types::CONS_TWO_BYTE_STRING_TYPE => {
                FastJsonStringifierResult::CHANGE_ENCODING
            }
            instance_types::HEAP_NUMBER_TYPE => {
                self.serialize_double(cast::<HeapNumber, HeapObject, _, Tagged<HeapNumber>>(obj).value());
                FastJsonStringifierResult::SUCCESS
            }
            instance_types::ODDBALL_TYPE => match cast::<Oddball, HeapObject, _, Tagged<Oddball>>(obj).kind() {
                Oddball::FALSE => {
                    self.append_c_string_literal::<6>(Ptr::new(rt::literal(b"false\0")));
                    FastJsonStringifierResult::SUCCESS
                }
                Oddball::TRUE => {
                    self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"true\0")));
                    FastJsonStringifierResult::SUCCESS
                }
                Oddball::NULL => {
                    self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                    FastJsonStringifierResult::SUCCESS
                }
                _ => FastJsonStringifierResult::UNDEFINED,
            },
            instance_types::SYMBOL_TYPE => FastJsonStringifierResult::UNDEFINED,
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE => {
                self.serialize_js_primitive_wrapper(cast::<JSPrimitiveWrapper, HeapObject, _, _>(obj), no_gc.p())
            }
            instance_types::JS_OBJECT_TYPE => FastJsonStringifierResult::JS_OBJECT,
            instance_types::JS_ARRAY_TYPE => FastJsonStringifierResult::JS_ARRAY,
            _ => FastJsonStringifierResult::SLOW_PATH,
        }
    }

    pub unsafe fn try_serialize_simple_object_raw(
        p0: *mut Self,
        p1: TaggedUnion<JSAny, TaggedObject>,
    ) -> FastJsonStringifierResult {
        (*p0).try_serialize_simple_object(p1)
    }

    #[inline(always)]
    pub unsafe fn serialize_js_object(
        &self,
        obj: Tagged<JSObject>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        let map = obj.map();
        if !can_fast_serialize_js_object_fast_path(obj, self.initial_jsobject_proto, map, self.isolate) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        self.append_character(b'{' as i8);
        let nof_descriptors = map.number_of_own_descriptors() as u16;
        let in_object_properties = map.get_in_object_properties() as u8;
        let in_object_properties_start = map.get_in_object_properties_start_in_words();
        let descriptors = map.instance_descriptors();
        match descriptors.fast_iterable() {
            FastIterableState::JsonFast => {
                self.push_record_for_fast_object(obj, map);
                Self::serialize_fast_containers(self.p().raw(), false, no_gc.raw())
            }
            FastIterableState::Unknown => self.resume_js_object_unknown(
                obj,
                0,
                nof_descriptors,
                in_object_properties,
                in_object_properties_start,
                descriptors,
                false,
                no_gc,
            ),
            FastIterableState::JsonSlow => self.resume_js_object_json_slow(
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

    pub unsafe fn serialize_fast_containers(
        this: *mut Self,
        comma: bool,
        _no_gc: *const DisallowGarbageCollection,
    ) -> FastJsonStringifierResult {
        let mut stop = Stop { comma, needed: 0, value: 0 };
        loop {
            match write_usual(this, &raw mut stop) {
                Reason::Done => return FastJsonStringifierResult::SUCCESS,
                Reason::Space => {
                    if !OutBuffer::<u8>::ensure_capacity_raw(&raw mut (*this).buffer, stop.needed) {
                        return FastJsonStringifierResult::SLOW_PATH;
                    }
                    // `write_usual` counts the elements up to an interrupt anew in each piece of the buffer, and with long elements it never comes so far.
                    let result = Self::handle_interrupt_raw(this);
                    if result != FastJsonStringifierResult::SUCCESS {
                        return result;
                    }
                }
                Reason::Number => Self::serialize_double_raw(
                    this,
                    HeapNumber::value_raw(stop.value.wrapping_sub(TAG) as *const HeapNumber),
                ),
                Reason::Interrupt => {
                    let result = Self::handle_interrupt_raw(this);
                    if result != FastJsonStringifierResult::SUCCESS {
                        return result;
                    }
                }
                Reason::Unusual => {
                    let result = write_any(this, &raw mut stop.comma);
                    if result != FastJsonStringifierResult::SUCCESS {
                        return result;
                    }
                }
            }
        }
    }

    #[inline(always)]
    pub unsafe fn resume_js_object_json_slow(
        &self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        mut comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        let range = InternalIndexRange::with_max(start_descriptor_idx as usize, nof_descriptors as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                // DCHECK_LE(i.as_uint32(), MAX_NUMBER_OF_DESCRIPTORS);
                let descriptor_idx = i.as_uint32() as u16;
                let name = descriptors.get_key(i);
                if is_symbol_heap_object(name.base) {
                    break 'next;
                }
                let details = descriptors.get_details(i);
                if details.is_dont_enum() {
                    break 'next;
                }
                if !matches!(details.location(), PropertyLocation::Field) {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                // DCHECK_EQ(PropertyKind::Data, details.kind());
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = obj.property_array().base;
                    // DCHECK_LE(PropertyArray::offset_in_words_to_index(details.field_offset()),
                    //     obj->property_array()->length().value());
                }
                let offset = details.field_offset() as i32 * TAGGED_SIZE;
                let property = <TaggedField<JSAny>>::relaxed_load::<TaggedUnion<JSAny, TaggedObject>>(storage, offset);
                // DCHECK(is_internalized_string(name));
                let key_name = cast::<String, Name, _, Tagged<String>>(name);
                if is_undefined_object(property.base) || is_symbol(property.base) {
                    break 'next;
                }
                let key_result = self.serialize_object_key(key_name, comma, no_gc);
                if !matches!(key_result, FastJsonStringifierObjectKeyResult::Success) {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::SlowPath) {
                        return FastJsonStringifierResult::SLOW_PATH;
                    }
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::ChangeEncoding) {
                        self.push_record(
                            ContinuationRecordType::ObjectResume_SlowIterable,
                            obj,
                            descriptor_idx.wrapping_add(1),
                            nof_descriptors,
                            in_object_properties,
                            in_object_properties_start,
                            descriptors,
                        );
                        if is_js_object_exact(property.base) {
                            self.stack.emplace_back(Ptr::to(&mut ContinuationRecord::for_js_object(property)));
                        } else if is_js_array(property.base) {
                            self.stack.emplace_back(Ptr::to(&mut ContinuationRecord::for_js_array(property)));
                        } else {
                            self.stack.emplace_back(Ptr::to(&mut ContinuationRecord::for_simple_object(property)));
                        }
                        self.stack.emplace_back(Ptr::to(&mut ContinuationRecord::for_object_key(key_name, comma)));
                        return FastJsonStringifierResult::CHANGE_ENCODING;
                    }
                }
                // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
                // serialize_js_primitive_wrapper for explanation.
                let result = self.try_serialize_simple_object(property);
                match result {
                    FastJsonStringifierResult::SUCCESS => {
                        comma = true;
                    }
                    FastJsonStringifierResult::UNDEFINED => {}
                    FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                        self.push_record(
                            ContinuationRecordType::ObjectResume_SlowIterable,
                            obj,
                            descriptor_idx.wrapping_add(1),
                            nof_descriptors,
                            in_object_properties,
                            in_object_properties_start,
                            descriptors,
                        );
                        self.m().next = property;
                        return result;
                    }
                    FastJsonStringifierResult::CHANGE_ENCODING => {
                        self.push_record(
                            ContinuationRecordType::ObjectResume_SlowIterable,
                            obj,
                            descriptor_idx.wrapping_add(1),
                            nof_descriptors,
                            in_object_properties,
                            in_object_properties_start,
                            descriptors,
                        );
                        self.stack.push_back(ContinuationRecord::for_simple_object(property));
                        return result;
                    }
                    FastJsonStringifierResult::SLOW_PATH | FastJsonStringifierResult::EXCEPTION => return result,
                }
            }
            begin.inc();
        }
        self.append_character(b'}' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    #[inline(always)]
    pub unsafe fn resume_js_object_unknown(
        &self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        mut comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        let range = InternalIndexRange::with_max(start_descriptor_idx as usize, nof_descriptors as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                // We don't deal with dictionary mode objects on the fast-path, so the index
                // is guaranteed to be less than uint16_t::max.
                // DCHECK_LE(i.as_uint32(), MAX_NUMBER_OF_DESCRIPTORS);
                let descriptor_idx = i.as_uint32() as u16;
                let name = descriptors.get_key(i);
                if is_symbol_heap_object(name.base) {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    break 'next;
                }
                let details = descriptors.get_details(i);
                if details.is_dont_enum() {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    break 'next;
                }
                if !matches!(details.location(), PropertyLocation::Field) {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    return FastJsonStringifierResult::SLOW_PATH;
                }
                // DCHECK_EQ(PropertyKind::Data, details.kind());
                // Load the property using the offset stored in the property details.
                let mut storage = obj.base;
                if !details.is_in_object() {
                    storage = obj.property_array().base;
                    // DCHECK_LE(PropertyArray::offset_in_words_to_index(details.field_offset()),
                    //     obj->property_array()->length().value());
                }
                let offset = details.field_offset() as i32 * TAGGED_SIZE;
                let property = <TaggedField<JSAny>>::relaxed_load::<TaggedUnion<JSAny, TaggedObject>>(storage, offset);
                // DCHECK(is_internalized_string(name));
                let key_name = cast::<String, Name, _, Tagged<String>>(name);
                if is_undefined_object(property.base) || is_symbol(property.base) {
                    // Even if we don't serialize the key, check if it is fast iterable to
                    // avoid false positives in DescriptorArray::fast_iterable.
                    if !is_fast_key(key_name, no_gc) {
                        descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    }
                    break 'next;
                }
                let key_result = self.serialize_object_key(key_name, comma, no_gc);
                if !matches!(key_result, FastJsonStringifierObjectKeyResult::Success) {
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::SlowPath) {
                        return FastJsonStringifierResult::SLOW_PATH;
                    }
                    if matches!(key_result, FastJsonStringifierObjectKeyResult::ChangeEncoding) {
                        self.push_record(
                            ContinuationRecordType::ObjectResume_Uninitialized,
                            obj,
                            descriptor_idx.wrapping_add(1),
                            nof_descriptors,
                            in_object_properties,
                            in_object_properties_start,
                            descriptors,
                        );
                        if is_js_object_exact(property.base) {
                            self.stack.emplace_back(Ptr::to(&mut ContinuationRecord::for_js_object(property)));
                        } else if is_js_array(property.base) {
                            self.stack.emplace_back(Ptr::to(&mut ContinuationRecord::for_js_array(property)));
                        } else {
                            self.stack.emplace_back(Ptr::to(&mut ContinuationRecord::for_simple_object(property)));
                        }
                        self.stack.emplace_back(Ptr::to(&mut ContinuationRecord::for_object_key(key_name, comma)));
                        return FastJsonStringifierResult::CHANGE_ENCODING;
                    }
                }
                // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
                // serialize_js_primitive_wrapper for explanation.
                let result = self.try_serialize_simple_object(property);
                match result {
                    FastJsonStringifierResult::SUCCESS => {
                        comma = true;
                    }
                    FastJsonStringifierResult::UNDEFINED => {}
                    FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY => {
                        self.push_record(
                            ContinuationRecordType::ObjectResume_Uninitialized,
                            obj,
                            descriptor_idx.wrapping_add(1),
                            nof_descriptors,
                            in_object_properties,
                            in_object_properties_start,
                            descriptors,
                        );
                        self.m().next = property;
                        return result;
                    }
                    FastJsonStringifierResult::CHANGE_ENCODING => {
                        self.push_record(
                            ContinuationRecordType::ObjectResume_Uninitialized,
                            obj,
                            descriptor_idx.wrapping_add(1),
                            nof_descriptors,
                            in_object_properties,
                            in_object_properties_start,
                            descriptors,
                        );
                        self.stack.push_back(ContinuationRecord::for_simple_object(property));
                        return result;
                    }
                    FastJsonStringifierResult::SLOW_PATH | FastJsonStringifierResult::EXCEPTION => return result,
                }
            }
            begin.inc();
        }
        self.append_character(b'}' as i8);
        if nof_descriptors as i32 == descriptors.number_of_descriptors() as i32 {
            descriptors.set_fast_iterable_if(FastIterableState::JsonFast, FastIterableState::Unknown);
        }
        FastJsonStringifierResult::SUCCESS
    }

    pub unsafe fn can_fast_serialize_js_array_raw(p0: *const Self, p1: Tagged<JSArray>, p2: ElementsKind) -> bool {
        (*p0).can_fast_serialize_js_array(p1, p2)
    }

    pub unsafe fn serialize_js_array(
        &self,
        array: Tagged<JSArray>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        let kind = array.get_elements_kind();
        if !self.can_fast_serialize_js_array(array, kind) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        let length = cast::<Smi, Number, _, TaggedSmi>(array.length()).value() as u32;
        if length == 0 {
            self.append_c_string_literal::<3>(Ptr::new(rt::literal(b"[]\0")));
            return FastJsonStringifierResult::SUCCESS;
        }
        if !is_object_elements_kind(kind) {
            return self.serialize_numbers(array.elements(), kind, length);
        }
        self.append_character(b'[' as i8);
        self.push_record_fixed_array_base(ContinuationRecordType::ArrayResume, array.elements(), 0, length);
        Self::serialize_fast_containers(self.p().raw(), false, no_gc.raw())
    }

    #[inline(never)]
    pub unsafe fn serialize_numbers(
        &self,
        elements: Tagged<FixedArrayBase>,
        kind: ElementsKind,
        length: u32,
    ) -> FastJsonStringifierResult {
        // DCHECK_LT(0, length);
        // GCMole doesn't handle NoGC interrupts correctly.
        self.append_character(b'[' as i8);
        let mut i: u32 = 0;
        loop {
            let end: u32 = if length.wrapping_sub(i) <= ARRAY_INTERRUPT_LENGTH {
                length
            } else {
                i.wrapping_add(ARRAY_INTERRUPT_LENGTH)
            };
            if is_double_elements_kind(kind) {
                let doubles = cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(elements);
                while i < end {
                    self.separator(i > 0);
                    if doubles.is_the_hole_isolate(self.isolate, i) {
                        self.append_c_string_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                    } else {
                        self.serialize_double(doubles.get_scalar(i));
                    }
                    i += 1;
                }
            } else {
                let smis = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(elements);
                let mut cursor = self.buffer.cursor();
                while i < end {
                    // optional comma
                    self.buffer.ensure_capacity_at(cursor.p(), (1 + MAX_SMI_LENGTH) as usize);
                    // DCHECK(ok);  // Extending by so few characters will never fail.
                    *cursor.m() = b',';
                    cursor = cursor.offset(if i > 0 { 1i32 } else { 0i32 } as isize);
                    let value = smis.get(i);
                    if is_smi_object(value) {
                        Self::write_smi(cursor.p(), cast::<Smi, Object, _, _>(value));
                    } else {
                        // DCHECK(is_the_hole(value));
                        Self::write_literal::<5>(cursor.p(), Ptr::new(rt::literal(b"null\0")));
                    }
                    i += 1;
                }
                self.buffer.set_cursor(cursor);
            }
            if i == length {
                break;
            }
            let result = self.handle_interrupt();
            if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                return result;
            }
        }
        self.append_character(b']' as i8);
        FastJsonStringifierResult::SUCCESS
    }

    pub unsafe fn serialize_numbers_raw(
        p0: *mut Self,
        p1: Tagged<FixedArrayBase>,
        p2: ElementsKind,
        p3: u32,
    ) -> FastJsonStringifierResult {
        (*p0).serialize_numbers(p1, p2, p3)
    }

    #[inline(always)]
    pub unsafe fn serialize_object(
        &self,
        object: TaggedUnion<JSAny, TaggedObject>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        // Initial checks if using the fast-path is possible in general.
        if !object.is_smi() && (is_js_object(object.base) || is_js_array(object.base)) {
            let obj = cast::<HeapObject, JSAny, _, TaggedHeapObject>(object);
            // Load initial JSObject/JSArray prototypes from native context.
            let meta_map = obj.map().map();
            // Don't deal with context-less meta maps.
            if meta_map.base.base.eq(ReadOnlyRoots::from_isolate(self.isolate).meta_map().base.base.base) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            let native_context = meta_map.native_context();
            self.m().initial_jsobject_proto = native_context.initial_object_prototype().base;
            self.m().initial_jsarray_proto = native_context.initial_array_prototype().base;
            // Prototypes don't have interesting properties (toJSON).
            if self.initial_jsarray_proto.map().may_have_interesting_properties() {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            if self.initial_jsobject_proto.map().may_have_interesting_properties() {
                return FastJsonStringifierResult::SLOW_PATH;
            }
            // JSArray's prototype is the initial object prototype.
            let jsarray_proto_proto = self.initial_jsarray_proto.map().prototype().base;
            if jsarray_proto_proto.base.ne(self.initial_jsobject_proto.base) {
                return FastJsonStringifierResult::SLOW_PATH;
            }
        }
        // try_serialize_simple_object won't trigger GCs. See DisableGCMole scopes in
        // serialize_js_primitive_wrapper for explanation.
        // Serialize object.
        let result = self.try_serialize_simple_object(object);
        if matches!(result, FastJsonStringifierResult::CHANGE_ENCODING) {
            // DCHECK(IsString(object) || is_string_wrapper(object));
            self.stack.push_back(ContinuationRecord::for_simple_object(object));
            return result;
        }
        if !matches!(result, FastJsonStringifierResult::JS_OBJECT | FastJsonStringifierResult::JS_ARRAY) {
            return result;
        }
        self.m().next = object;
        self.serialize_object_fast_json_stringifier_result(result, no_gc)
    }

    pub unsafe fn serialize_object_fast_json_stringifier_result(
        &self,
        mut result: FastJsonStringifierResult,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult {
        // GCMole doesn't handle NoGC interrupts correctly.
        loop {
            self.m().interrupt_budget = self.interrupt_budget.wrapping_sub(1);
            if self.interrupt_budget == 0 {
                let interrupt_result = self.handle_interrupt_and_check_cycle();
                if !matches!(interrupt_result, FastJsonStringifierResult::SUCCESS) {
                    return interrupt_result;
                }
                self.m().interrupt_budget = GLOBAL_INTERRUPT_BUDGET;
            }
            if matches!(result, FastJsonStringifierResult::JS_OBJECT) {
                result = self.serialize_js_object(cast::<JSObject, JSAny, _, _>(self.next), no_gc);
                continue;
            }
            if matches!(result, FastJsonStringifierResult::JS_ARRAY) {
                result = self.serialize_js_array(cast::<JSArray, JSAny, _, _>(self.next), no_gc);
                continue;
            }
            if !matches!(result, FastJsonStringifierResult::SUCCESS) {
                return result;
            }
            if self.stack.empty() {
                return FastJsonStringifierResult::SUCCESS;
            }
            match self.stack.back_mut().type_() {
                ContinuationRecordType::Object => {
                    self.next.assign::<JSObject, _>(self.stack.back_mut().js_object());
                    self.stack.pop_back(1);
                    result = FastJsonStringifierResult::JS_OBJECT;
                }
                ContinuationRecordType::ObjectResume_Uninitialized => {
                    result = self.pop_and_resume_js_object::<{ FastIterableState::Unknown as u8 }>(no_gc);
                }
                ContinuationRecordType::ObjectResume_FastIterable | ContinuationRecordType::ArrayResume => {
                    result = Self::serialize_fast_containers(self.p().raw(), true, no_gc.raw());
                }
                ContinuationRecordType::ObjectResume_SlowIterable => {
                    result = self.pop_and_resume_js_object::<{ FastIterableState::JsonSlow as u8 }>(no_gc);
                }
                ContinuationRecordType::Array => {
                    self.next.assign::<JSArray, _>(self.stack.back_mut().js_array());
                    self.stack.pop_back(1);
                    result = FastJsonStringifierResult::JS_ARRAY;
                }
                _ => {
                    unreachable!();
                }
            }
        }
    }

    pub unsafe fn handle_interrupt_raw(p0: *mut Self) -> FastJsonStringifierResult { (*p0).handle_interrupt() }

    pub unsafe fn handle_interrupt_and_check_cycle_raw(p0: *mut Self) -> FastJsonStringifierResult {
        (*p0).handle_interrupt_and_check_cycle()
    }

    /// These write at {cursor} and advance it. The caller has ensured capacity.
    #[inline(always)]
    pub unsafe fn write_quoted_string(
        cursor: Ptr<Ptr<u8>>,
        chars: Ptr<u8>,
        length: usize,
        no_gc: DisallowGarbageCollection,
    ) -> bool {
        let mut needs_escaping = false;
        let v = *cursor;
        *cursor.m() = v.add(1);
        *v.m() = b'"';
        let mut i: usize = 0;
        loop {
            let copied = copy_until_escape::<
                _,
                { COPY_UNTIL_ESCAPE_BLOCK_CHARS },
                { PACKED_CHARS_USIZE },
                { PACKED_CHARS_U32 },
            >(*cursor, chars.add(i), length.wrapping_sub(i));
            *cursor.m() = (*cursor).add(copied);
            i = i.wrapping_add(copied);
            if i == length {
                break;
            }
            needs_escaping = true;
            i = i.wrapping_add(Self::write_escaped_char(cursor, chars.add(i), length.wrapping_sub(i)));
        }
        let v_2 = *cursor;
        *cursor.m() = v_2.add(1);
        *v_2.m() = b'"';
        needs_escaping
    }

    #[inline(always)]
    pub unsafe fn write_quoted_string_is_key(
        cursor: Ptr<Ptr<u8>>,
        chars: Ptr<u8>,
        length: usize,
        no_gc: DisallowGarbageCollection,
    ) -> bool {
        let mut needs_escaping = false;
        let v = *cursor;
        *cursor.m() = v.add(1);
        *v.m() = b'"';
        let mut i: usize = 0;
        loop {
            let copied = copy_until_escape::<
                _,
                { COPY_UNTIL_ESCAPE_BLOCK_CHARS },
                { PACKED_CHARS_USIZE },
                { PACKED_CHARS_U32 },
            >(*cursor, chars.add(i), length.wrapping_sub(i));
            *cursor.m() = (*cursor).add(copied);
            i = i.wrapping_add(copied);
            if i == length {
                break;
            }
            needs_escaping = true;
            i = i.wrapping_add(Self::write_escaped_char(cursor, chars.add(i), length.wrapping_sub(i)));
        }
        let v_2 = *cursor;
        *cursor.m() = v_2.add(1);
        *v_2.m() = b'"';
        let v_3 = *cursor;
        *cursor.m() = v_3.add(1);
        *v_3.m() = b':';
        needs_escaping
    }
}

/// sizeof(string) includes \0.
pub const MAX_SMI_LENGTH: u32 = (c"-2147483648".to_bytes_with_nul().len() - 1) as u32;

pub const KEY_EXTRA_LENGTH: u32 = 4;

pub const GLOBAL_INTERRUPT_BUDGET: u32 = 200000;

pub const ARRAY_INTERRUPT_LENGTH: u32 = 4000;

pub const FAST_JSON_STRINGIFIER_SERIALIZE_DOUBLE_BUFFER_SIZE: u32 = 100;

/// The slow path flattens strings, which pays for long ones that are
/// serialized again. Short ones aren't worth leaving the fast path.
pub const MAX_ROPE_LENGTH: u32 = (64 * KB) as u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<Char> {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub this_: Ptr<FastJsonStringifier<Char>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure<Char> {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub this_: Ptr<FastJsonStringifier<Char>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<Char> {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub this_: Ptr<FastJsonStringifier<Char>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<Char> {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub this_: Ptr<FastJsonStringifier<Char>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<Char> {
    pub string: Ptr<Tagged<String>>,
    pub _of: PhantomData<Char>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<Char> {
    pub _empty: u8,
    pub _of: PhantomData<Char>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<Char> {
    pub _empty: u8,
    pub _of: PhantomData<Char>,
}

impl rt::Destroy for FastJsonStringifier<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastJsonStringifier<u8>) { FastJsonStringifier::<u8>::destroy(&*this) }
}

pub trait AppendCharacter: Sized {
    unsafe fn append_character(&self, c: i8);
}

pub trait WriteQuotedString<Char, SrcChar, const IS_KEY: bool>: Sized {
    unsafe fn write_quoted_string(
        cursor: Ptr<Ptr<Char>>,
        chars: Ptr<SrcChar>,
        length: usize,
        no_gc: DisallowGarbageCollection,
    ) -> bool;
}

#[inline(always)]
pub unsafe fn can_fast_serialize_js_array_fast_path(
    object: Tagged<JSArray>,
    initial_proto: TaggedHeapObject,
    isolate: Ptr<Isolate>,
) -> bool {
    // Check if the prototype is the initial array prototype without interesting
    // properties (toJSON).
    let map = object.map();
    if map.may_have_interesting_properties() {
        return false;
    }
    let proto = map.prototype().base;
    // Note: This will also fail for sub-objects in different native contexts.
    // This should be rare and bailing-out to the slow-path is fine.
    proto.base.eq(initial_proto.base)
}

#[inline(always)]
pub unsafe fn can_fast_serialize_js_object_fast_path(
    object: Tagged<JSObject>,
    initial_proto: TaggedHeapObject,
    map: Tagged<Map>,
    isolate: Ptr<Isolate>,
) -> bool {
    if is_custom_elements_receiver_map(map) {
        return false;
    }
    if !object.has_fast_properties() {
        return false;
    }
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let elements = object.elements();
    if elements.base.base.ne(roots.empty_fixed_array().base.base.base)
        && elements.base.base.ne(roots.empty_slow_element_dictionary().base.base.base)
    {
        return false;
    }
    if map.may_have_interesting_properties() {
        return false;
    }
    let proto = map.prototype().base;
    // Note: This will also fail for sub-objects in different native contexts.
    // This should be rare and bailing-out to the slow-path is fine.
    proto.base.eq(initial_proto.base)
}

pub unsafe fn can_fast_serialize_js_object_fast_path_raw(
    p0: Tagged<JSObject>,
    p1: TaggedHeapObject,
    p2: Tagged<Map>,
    p3: *mut Isolate,
) -> bool {
    can_fast_serialize_js_object_fast_path(p0, p1, p2, Ptr::new(p3))
}

pub trait WriteSmi<Char>: Sized {
    unsafe fn write_smi(cursor: Ptr<Ptr<Char>>, object: TaggedSmi);
}

pub trait WriteNumber<Char, const BUFFER_SIZE: u32, const N: usize>: Sized {
    unsafe fn write_number(cursor: Ptr<Ptr<Char>>, to_string: impl Fn(Vector<i8>) -> string_view + Copy);
}

rt::forward!(FastJsonStringifier<u8> as WriteSmi<u8>: write_smi(cursor: Ptr<Ptr<u8>>, object: TaggedSmi) = Self::write_smi);
rt::forward!(FastJsonStringifier<u16> as WriteSmi<u16>: write_smi(cursor: Ptr<Ptr<u16>>, object: TaggedSmi) = Self::write_smi);

impl FastJsonStringifier<u8> {
    /// {to_string} converts a number with the help of a buffer of {kBufferSize}
    /// characters. There has to be capacity for as many.
    #[inline(always)]
    pub unsafe fn write_number<const N: usize>(
        cursor: Ptr<Ptr<u8>>,
        to_string: impl Fn(Vector<i8>) -> string_view + Copy,
    ) {
        // Convert in place. The result may be elsewhere in the buffer, or be a
        // constant.
        let start = (*cursor).cast::<i8>();
        let str_: string_view = to_string(Vector::with_data(start, N));
        if str_.data() != start {
            mem_move(start.cast(), str_.data().cast(), str_.length());
        }
        *cursor.m() = (*cursor).add(str_.length());
    }

    #[inline(always)]
    pub unsafe fn serialize_string(
        &self,
        obj: TaggedHeapObject,
        no_gc: DisallowGarbageCollection,
    ) -> FastJsonStringifierResult {
        FastJsonStringifierResult::CHANGE_ENCODING
    }
}

impl FastJsonStringifier<u16> {
    #[inline(always)]
    pub unsafe fn write_number<const N: usize>(
        cursor: Ptr<Ptr<u16>>,
        to_string: impl Fn(Vector<i8>) -> string_view + Copy,
    ) {
        rt::local!(chars, [i8; N]);
        let str_: string_view = to_string(Vector::<i8>::with_data(chars.cast(), N));
        copy_chars_u8_u16_2((*cursor).raw(), str_.data().raw() as *const u8, str_.length());
        *cursor.m() = (*cursor).add(str_.length());
    }

    #[inline(always)]
    pub unsafe fn write_quoted_string<SrcChar: Copy>(
        cursor: Ptr<Ptr<u16>>,
        chars: Ptr<SrcChar>,
        length: usize,
        no_gc: DisallowGarbageCollection,
    ) -> bool
    where
        Ptr<u16>: CopyUntilEscape<SrcChar>,
        Self: WriteEscapedChar<u16, SrcChar>,
    {
        let mut needs_escaping = false;
        let v = *cursor;
        *cursor.m() = v.add(1);
        *v.m() = b'"' as u16;
        let mut i: usize = 0;
        loop {
            let copied = <Ptr<u16> as CopyUntilEscape<SrcChar>>::copy_until_escape(
                *cursor,
                chars.add(i),
                length.wrapping_sub(i),
            );
            *cursor.m() = (*cursor).add(copied);
            i = i.wrapping_add(copied);
            if i == length {
                break;
            }
            needs_escaping = true;
            i = i.wrapping_add(<Self as WriteEscapedChar<u16, SrcChar>>::write_escaped_char(
                cursor,
                chars.add(i),
                length.wrapping_sub(i),
            ));
        }
        let v_2 = *cursor;
        *cursor.m() = v_2.add(1);
        *v_2.m() = b'"' as u16;
        needs_escaping
    }

    #[inline(always)]
    pub unsafe fn write_quoted_string_is_key<SrcChar: Copy>(
        cursor: Ptr<Ptr<u16>>,
        chars: Ptr<SrcChar>,
        length: usize,
        no_gc: DisallowGarbageCollection,
    ) -> bool
    where
        Ptr<u16>: CopyUntilEscape<SrcChar>,
        Self: WriteEscapedChar<u16, SrcChar>,
    {
        let mut needs_escaping = false;
        let v = *cursor;
        *cursor.m() = v.add(1);
        *v.m() = b'"' as u16;
        let mut i: usize = 0;
        loop {
            let copied = <Ptr<u16> as CopyUntilEscape<SrcChar>>::copy_until_escape(
                *cursor,
                chars.add(i),
                length.wrapping_sub(i),
            );
            *cursor.m() = (*cursor).add(copied);
            i = i.wrapping_add(copied);
            if i == length {
                break;
            }
            needs_escaping = true;
            i = i.wrapping_add(<Self as WriteEscapedChar<u16, SrcChar>>::write_escaped_char(
                cursor,
                chars.add(i),
                length.wrapping_sub(i),
            ));
        }
        let v_2 = *cursor;
        *cursor.m() = v_2.add(1);
        *v_2.m() = b'"' as u16;
        let v_3 = *cursor;
        *cursor.m() = v_3.add(1);
        *v_3.m() = b':' as u16;
        needs_escaping
    }
}

impl<const N: u32, const N_2: usize> WriteNumber<u8, N, N_2> for FastJsonStringifier<u8> {
    #[inline(always)]
    unsafe fn write_number(cursor: Ptr<Ptr<u8>>, to_string: impl Fn(Vector<i8>) -> string_view + Copy) {
        FastJsonStringifier::<u8>::write_number::<N_2>(cursor, to_string)
    }
}

impl<const N: u32, const N_2: usize> WriteNumber<u16, N, N_2> for FastJsonStringifier<u16> {
    #[inline(always)]
    unsafe fn write_number(cursor: Ptr<Ptr<u16>>, to_string: impl Fn(Vector<i8>) -> string_view + Copy) {
        FastJsonStringifier::<u16>::write_number::<N_2>(cursor, to_string)
    }
}

/// Copies {size} bytes as two blocks that may overlap.
#[inline(always)]
pub unsafe fn copy_two_blocks_usize(dst: Ptr<u8>, src: Ptr<u8>, size: usize) {
    // DCHECK_LE(sizeof(Block), size);
    // DCHECK_LE(size, 2 * sizeof(Block));
    let mut first = rt::room!(array<usize, 2>);
    let mut last = rt::room!(array<usize, 2>);
    rt::memcpy_inline(first.p().cast::<rt::c_void>(), src.cast::<rt::c_void>(), size_of::<array<usize, 2>>());
    rt::memcpy_inline(
        last.p().cast::<rt::c_void>(),
        src.add(size).offset((size_of::<array<usize, 2>>() as isize).wrapping_neg()).cast::<rt::c_void>(),
        size_of::<array<usize, 2>>(),
    );
    rt::memcpy_inline(dst.cast::<rt::c_void>(), first.p().cast::<rt::c_void>(), size_of::<array<usize, 2>>());
    rt::memcpy_inline(
        dst.add(size).offset((size_of::<array<usize, 2>>() as isize).wrapping_neg()).cast::<rt::c_void>(),
        last.p().cast::<rt::c_void>(),
        size_of::<array<usize, 2>>(),
    );
}

#[inline(always)]
pub unsafe fn copy_two_blocks<Block: Copy>(dst: Ptr<u8>, src: Ptr<u8>, size: usize) {
    // DCHECK_LE(sizeof(Block), size);
    // DCHECK_LE(size, 2 * sizeof(Block));
    let first: Block = src.cast::<Block>().read_unaligned();
    let last: Block =
        src.add(size).offset((size_of::<Block>() as isize).wrapping_neg()).cast::<Block>().read_unaligned();
    dst.cast::<Block>().write_unaligned(first);
    dst.add(size).offset((size_of::<Block>() as isize).wrapping_neg()).cast::<Block>().write_unaligned(last);
}

/// Copies strings that are probably short, and of all lengths: a few compares
/// are predicted better than a jump for each length.
#[inline(always)]
pub unsafe fn copy_short_string_u8(dst: Ptr<u8>, src: Ptr<u8>, length: usize) {
    let size = length.wrapping_mul(size_of::<u8>());
    let dst_bytes = dst;
    let src_bytes = src;
    if size < 4 {
        for i in 0..length {
            *dst.add(i).m() = *src.add(i);
        }
    } else if size <= 8 {
        copy_two_blocks::<u32>(dst_bytes, src_bytes, size);
    } else if size <= 16 {
        copy_two_blocks::<usize>(dst_bytes, src_bytes, size);
    } else if size <= 32 {
        copy_two_blocks_usize(dst_bytes, src_bytes, size);
    } else {
        copy_chars_u8_u8(dst.raw(), src.raw(), length);
    }
}

#[inline(always)]
pub unsafe fn copy_short_string_u16(dst: Ptr<u16>, src: Ptr<u8>, length: usize) {
    copy_chars_u8_u16_2(dst.raw(), src.raw(), length);
}

/// Copies a block of 16 bytes, and returns the index of the first character in
/// it that needs escaping, or the number of characters in the block.
#[inline(always)]
pub unsafe fn copy_block_until_escape_u8(dst: Ptr<u8>, src: Ptr<u8>) -> usize {
    let tag = rt::room!(Simd<u8, 16>);
    let input = load_u(tag, src);
    // TODO(floitsch): use operators for the comparisons when they are available
    // on RISC-V.
    let has_lt_0x20 = lt(input, set_u8(tag, 0x20));
    let has_0x22 = eq(input, set_u8(tag, 0x22));
    let has_0x5c = eq(input, set_u8(tag, 0x5c));
    let needs_escape = or_mask128(or_mask128(has_lt_0x20, has_0x22), has_0x5c);
    store_u(input, tag, dst);
    if all_false(tag, needs_escape) {
        return BLOCK_CHARS;
    }
    find_known_first_true(tag, needs_escape)
}

#[inline(always)]
pub unsafe fn copy_block_until_escape_u16_u8(dst: Ptr<u16>, src: Ptr<u8>) -> usize {
    let tag = rt::room!(Simd<u8, 16>);
    let input = load_u(tag, src);
    // TODO(floitsch): use operators for the comparisons when they are available
    // on RISC-V.
    let has_lt_0x20 = lt(input, set_u8(tag, 0x20));
    let has_0x22 = eq(input, set_u8(tag, 0x22));
    let has_0x5c = eq(input, set_u8(tag, 0x5c));
    let needs_escape = or_mask128(or_mask128(has_lt_0x20, has_0x22), has_0x5c);
    copy_n_usize(src, BLOCK_CHARS, dst);
    if all_false(tag, needs_escape) {
        return BLOCK_CHARS;
    }
    find_known_first_true(tag, needs_escape)
}

#[inline(always)]
pub unsafe fn copy_block_until_escape_u16_u16(dst: Ptr<u16>, src: Ptr<u16>) -> usize {
    let tag = rt::room!(Simd<u16, 8>);
    let input = load_u(tag, src);
    // TODO(floitsch): use operators for the comparisons when they are available
    // on RISC-V.
    let has_lt_0x20 = lt(input, set_u16(tag, 0x20));
    let has_0x22 = eq(input, set_u16(tag, 0x22));
    let has_0x5c = eq(input, set_u16(tag, 0x5c));
    let mut needs_escape = or_mask128(or_mask128(has_lt_0x20, has_0x22), has_0x5c);
    // Checks input >= 0xd800 && input <= 0xdfff.
    let has_surrogate = eq(and(input, set_u16(tag, 0xf800)), set_u16(tag, 0xd800));
    needs_escape = or_mask128(needs_escape, has_surrogate);
    store_u(input, tag, dst);
    if all_false(tag, needs_escape) {
        return BLOCK_CHARS_U16;
    }
    find_known_first_true(tag, needs_escape)
}

rt::forward!(Ptr<u8> as CopyBlockUntilEscape: copy_block_until_escape(dst: Self, src: Self) -> usize = copy_block_until_escape_u8);
rt::forward!(Ptr<u16> as CopyBlockUntilEscape: copy_block_until_escape(dst: Self, src: Self) -> usize = copy_block_until_escape_u16_u16);

pub const BLOCK_CHARS_U16: usize = 16 / size_of::<u16>();

pub const BLOCK_CHARS: usize = 16 / size_of::<u8>();

pub trait NeedsEscape<SrcChar>: Sized {
    unsafe fn needs_escape(input: Self) -> bool;
}

/// Copies {length} characters as two blocks that may overlap, unless one of them
/// needs escaping. Returns whether they were copied.
#[inline(always)]
pub unsafe fn copy_two_packed_without_escapes<PackedT: Copy, DstChar: Copy, const N: usize, const M: usize>(
    dst: Ptr<DstChar>,
    src: Ptr<DstChar>,
    length: usize,
) -> bool
where
    PackedT: NeedsEscape<DstChar>,
{
    // DCHECK_LE(kPackedChars, length);
    // DCHECK_LE(length, 2 * kPackedChars);
    let last = length.wrapping_sub(N);
    if <PackedT as NeedsEscape<DstChar>>::needs_escape(read_unaligned_value::<PackedT>(src.raw() as usize))
        || <PackedT as NeedsEscape<DstChar>>::needs_escape(
            read_unaligned_value::<PackedT>(src.add(last).raw() as usize),
        )
    {
        return false;
    }
    rt::memmove_inline(dst, src, M);
    rt::memmove_inline(dst.add(last), src.add(last), M);
    true
}

#[inline(always)]
pub unsafe fn copy_two_packed_without_escapes_u16<PackedT: Copy, const N: usize>(
    dst: Ptr<u16>,
    src: Ptr<u8>,
    length: usize,
) -> bool
where
    PackedT: NeedsEscape<u8>,
{
    // DCHECK_LE(kPackedChars, length);
    // DCHECK_LE(length, 2 * kPackedChars);
    let last = length.wrapping_sub(N);
    if <PackedT as NeedsEscape<u8>>::needs_escape(read_unaligned_value::<PackedT>(src.raw() as usize))
        || <PackedT as NeedsEscape<u8>>::needs_escape(read_unaligned_value::<PackedT>(src.add(last).raw() as usize))
    {
        return false;
    }
    copy_n_usize(src, N, dst);
    copy_n_usize(src.add(last), N, dst.add(last));
    true
}

pub const PACKED_CHARS_U32_U16: usize = size_of::<u32>() / size_of::<u16>();

pub const PACKED_CHARS_U32: usize = size_of::<u32>() / size_of::<u8>();

pub const PACKED_CHARS_USIZE_U16: usize = size_of::<usize>() / size_of::<u16>();

pub const PACKED_CHARS_USIZE: usize = size_of::<usize>() / size_of::<u8>();

pub trait DoNotEscape: Sized {
    unsafe fn do_not_escape(c: Self) -> bool;
}

pub trait CopyBlockUntilEscape: Sized {
    unsafe fn copy_block_until_escape(dst: Self, src: Self) -> usize;
}

/// Copies {src} up to the first character that needs escaping, and returns the
/// number of characters before it, or {length} if there is none. {dst} may be
/// written up to {length}.
#[inline(always)]
pub unsafe fn copy_until_escape<DstChar: Copy, const N: usize, const M: usize, const K: usize>(
    dst: Ptr<DstChar>,
    src: Ptr<DstChar>,
    length: usize,
) -> usize
where
    Ptr<DstChar>: CopyBlockUntilEscape,
    usize: NeedsEscape<DstChar>,
    u32: NeedsEscape<DstChar>,
    DstChar: DoNotEscape,
{
    if length >= N {
        let mut i: usize = 0;
        loop {
            let copied = <Ptr<DstChar> as CopyBlockUntilEscape>::copy_block_until_escape(dst.add(i), src.add(i));
            i = i.wrapping_add(copied);
            if copied < N || i == length {
                return i;
            }
            // The last block overlaps with the one before it.
            i = i.min(length.wrapping_sub(N));
        }
    }
    if length.wrapping_mul(size_of::<DstChar>()) >= size_of::<usize>() {
        if copy_two_packed_without_escapes::<usize, _, M, 8>(dst, src, length) {
            return length;
        }
    } else if length.wrapping_mul(size_of::<DstChar>()) >= size_of::<u32>() {
        if copy_two_packed_without_escapes::<u32, _, K, 4>(dst, src, length) {
            return length;
        }
    }
    for i in 0..length {
        if !<DstChar as DoNotEscape>::do_not_escape(*src.add(i)) {
            return i;
        }
        *dst.add(i).m() = *src.add(i);
    }
    length
}

#[inline(always)]
pub unsafe fn copy_until_escape_u16(dst: Ptr<u16>, src: Ptr<u8>, length: usize) -> usize {
    if length >= COPY_UNTIL_ESCAPE_BLOCK_CHARS {
        let mut i: usize = 0;
        loop {
            let copied = copy_block_until_escape_u16_u8(dst.add(i), src.add(i));
            i = i.wrapping_add(copied);
            if copied < COPY_UNTIL_ESCAPE_BLOCK_CHARS || i == length {
                return i;
            }
            // The last block overlaps with the one before it.
            i = i.min(length.wrapping_sub(COPY_UNTIL_ESCAPE_BLOCK_CHARS));
        }
    }
    if length.wrapping_mul(size_of::<u8>()) >= size_of::<usize>() {
        if copy_two_packed_without_escapes_u16::<usize, { PACKED_CHARS_USIZE }>(dst, src, length) {
            return length;
        }
    } else if length.wrapping_mul(size_of::<u8>()) >= size_of::<u32>() {
        if copy_two_packed_without_escapes_u16::<u32, { PACKED_CHARS_U32 }>(dst, src, length) {
            return length;
        }
    }
    for i in 0..length {
        if !do_not_escape(*src.add(i)) {
            return i;
        }
        *dst.add(i).m() = *src.add(i) as u16;
    }
    length
}

rt::forward!(Ptr<u8> as CopyUntilEscape<u8>: copy_until_escape(dst: Self, src: Self, length: usize) -> usize = copy_until_escape::<u8, { COPY_UNTIL_ESCAPE_BLOCK_CHARS }, { PACKED_CHARS_USIZE }, { PACKED_CHARS_U32 }>);
rt::forward!(Ptr<u16> as CopyUntilEscape<u16>: copy_until_escape(dst: Self, src: Self, length: usize) -> usize = copy_until_escape::<u16, { COPY_UNTIL_ESCAPE_BLOCK_CHARS_U16 }, { PACKED_CHARS_USIZE_U16 }, { PACKED_CHARS_U32_U16 }>);
rt::forward!(Ptr<u16> as CopyUntilEscape<u8>: copy_until_escape(dst: Self, src: Ptr<u8>, length: usize) -> usize = copy_until_escape_u16);

pub const COPY_UNTIL_ESCAPE_BLOCK_CHARS_U16: usize = 16 / size_of::<u16>();

pub const COPY_UNTIL_ESCAPE_BLOCK_CHARS: usize = 16 / size_of::<u8>();

pub unsafe fn get_builtin(isolate: Ptr<Isolate>, obj: Tagged<JSObject>, name: DirectHandle<Name>) -> Builtin {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_handle = direct_handle_tagged::<JSObject, _, Handle_2<JSObject>>(obj, isolate);
    rt::local!(
        it = LookupIterator::construct_with_lookup_start_object(
            isolate,
            DirectHandle::from_direct_handle_js_object(obj_handle),
            name,
            DirectHandle::from_direct_handle_js_object(obj_handle),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    if !it.is_found() {
        return builtin::NoBuiltinId;
    }
    if !matches!(it.state(), LookupIteratorState::DATA) {
        return builtin::NoBuiltinId;
    }
    let fun = DirectHandle::<Object, Handle<Object>>::from_handle(LookupIterator::get_data_value(
        it.raw(),
        AllowAllocation::new(false),
    ));
    if !is_js_function(fun.deref_object()) {
        return builtin::NoBuiltinId;
    }
    cast::<JSFunction, Object, _, Tagged<JSFunction>>(fun.deref_object())
        .code(IsolateForSandbox::from_isolate(isolate))
        .builtin_id()
}

impl<Char: Copy> FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<Char> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<SeqOneByteString>) -> FastJsonStringifierResult
    where
        FastJsonStringifier<Char>: WriteQuotedString<Char, u8, false>,
    {
        self.this_.serialize_string_seq_one_byte_string(str_.base, self.no_gc)
    }
}

impl FastJsonStringifierSerializeJSPrimitiveWrapperClosure<u8> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult {
        self.this_.serialize_string(str_.base, *self.no_gc)
    }
}

impl FastJsonStringifierSerializeJSPrimitiveWrapperClosure<u16> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult {
        self.this_.serialize_string_seq_two_byte_string(str_.base, self.no_gc)
    }
}

impl<Char: Copy> FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<Char> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<ExternalOneByteString>) -> FastJsonStringifierResult
    where
        FastJsonStringifier<Char>: WriteQuotedString<Char, u8, false>,
    {
        self.this_.serialize_string_external_one_byte_string(str_.base, self.no_gc)
    }
}

impl FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<u8> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult {
        self.this_.serialize_string(str_.base, *self.no_gc)
    }
}

impl FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<u16> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult {
        self.this_.serialize_string(str_.base, self.no_gc)
    }
}

impl<Char: Copy> FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<Char> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<ThinString>) -> FastJsonStringifierResult {
        self.string.assign::<InternalizedString, _>(str_.actual());
        // UNDEFINED is misused here to indicate that we continue after
        // unwrapping.
        FastJsonStringifierResult::UNDEFINED
    }
}

impl<Char: Copy> FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<Char> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<ConsString>) -> FastJsonStringifierResult {
        FastJsonStringifierResult::SLOW_PATH
    }
}

impl<Char: Copy> FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<Char> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<SlicedString>) -> FastJsonStringifierResult {
        FastJsonStringifierResult::SLOW_PATH
    }
}

rt::forward!(FastJsonStringifierSerializeJSPrimitiveWrapperClosure<u8> as CallWithStr: call(&self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult = Self::call);
rt::forward!(FastJsonStringifierSerializeJSPrimitiveWrapperClosure<u16> as CallWithStr: call(&self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult = Self::call);
rt::forward!(FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<u8> as CallWithStrExternalTwoByteString: call(&self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult = Self::call);
rt::forward!(FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<u16> as CallWithStrExternalTwoByteString: call(&self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult = Self::call);
rt::forward!(FastJsonStringifier<u8> as ResumeJsObject<{ FastIterableState::JsonSlow as u8 }>: resume_js_object(&self, obj: Tagged<JSObject>, start_descriptor_idx: u16, nof_descriptors: u16, in_object_properties: u8, in_object_properties_start: u8, descriptors: Tagged<DescriptorArray>, comma: bool, no_gc: Ptr<DisallowGarbageCollection>) -> FastJsonStringifierResult = Self::resume_js_object_json_slow);
rt::forward!(FastJsonStringifier<u8> as ResumeJsObject<{ FastIterableState::Unknown as u8 }>: resume_js_object(&self, obj: Tagged<JSObject>, start_descriptor_idx: u16, nof_descriptors: u16, in_object_properties: u8, in_object_properties_start: u8, descriptors: Tagged<DescriptorArray>, comma: bool, no_gc: Ptr<DisallowGarbageCollection>) -> FastJsonStringifierResult = Self::resume_js_object_unknown);
rt::forward!(FastJsonStringifier<u16> as ResumeJsObject<{ FastIterableState::JsonSlow as u8 }>: resume_js_object(&self, obj: Tagged<JSObject>, start_descriptor_idx: u16, nof_descriptors: u16, in_object_properties: u8, in_object_properties_start: u8, descriptors: Tagged<DescriptorArray>, comma: bool, no_gc: Ptr<DisallowGarbageCollection>) -> FastJsonStringifierResult = Self::resume_js_object_json_slow);
rt::forward!(FastJsonStringifier<u16> as ResumeJsObject<{ FastIterableState::Unknown as u8 }>: resume_js_object(&self, obj: Tagged<JSObject>, start_descriptor_idx: u16, nof_descriptors: u16, in_object_properties: u8, in_object_properties_start: u8, descriptors: Tagged<DescriptorArray>, comma: bool, no_gc: Ptr<DisallowGarbageCollection>) -> FastJsonStringifierResult = Self::resume_js_object_unknown);

pub trait ResumeJsObject<const FAST_ITERABLE_STATE: u8>: Sized {
    unsafe fn resume_js_object(
        &self,
        obj: Tagged<JSObject>,
        start_descriptor_idx: u16,
        nof_descriptors: u16,
        in_object_properties: u8,
        in_object_properties_start: u8,
        descriptors: Tagged<DescriptorArray>,
        comma: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> FastJsonStringifierResult;
}

pub trait CopyUntilEscape<SrcChar>: Sized {
    unsafe fn copy_until_escape(dst: Self, src: Ptr<SrcChar>, length: usize) -> usize;
}

pub trait WriteEscapedChar<Char, SrcChar>: Sized {
    unsafe fn write_escaped_char(cursor: Ptr<Ptr<Char>>, chars: Ptr<SrcChar>, length: usize) -> usize;
}

rt::forward!(FastJsonStringifier<u8> as WriteQuotedString<u8, u8, false>: write_quoted_string(cursor: Ptr<Ptr<u8>>, chars: Ptr<u8>, length: usize, no_gc: DisallowGarbageCollection) -> bool = Self::write_quoted_string);
rt::forward!(FastJsonStringifier<u8> as WriteQuotedString<u8, u8, true>: write_quoted_string(cursor: Ptr<Ptr<u8>>, chars: Ptr<u8>, length: usize, no_gc: DisallowGarbageCollection) -> bool = Self::write_quoted_string_is_key);

impl<SrcChar: Copy> WriteQuotedString<u16, SrcChar, false> for FastJsonStringifier<u16>
where
    Ptr<u16>: CopyUntilEscape<SrcChar>,
    Self: WriteEscapedChar<u16, SrcChar>,
{
    #[inline(always)]
    unsafe fn write_quoted_string(
        cursor: Ptr<Ptr<u16>>,
        chars: Ptr<SrcChar>,
        length: usize,
        no_gc: DisallowGarbageCollection,
    ) -> bool {
        FastJsonStringifier::<u16>::write_quoted_string::<SrcChar>(cursor, chars, length, no_gc)
    }
}

impl<SrcChar: Copy> WriteQuotedString<u16, SrcChar, true> for FastJsonStringifier<u16>
where
    Ptr<u16>: CopyUntilEscape<SrcChar>,
    Self: WriteEscapedChar<u16, SrcChar>,
{
    #[inline(always)]
    unsafe fn write_quoted_string(
        cursor: Ptr<Ptr<u16>>,
        chars: Ptr<SrcChar>,
        length: usize,
        no_gc: DisallowGarbageCollection,
    ) -> bool {
        FastJsonStringifier::<u16>::write_quoted_string_is_key::<SrcChar>(cursor, chars, length, no_gc)
    }
}

pub trait CopyN<_OutputIterator, T>: Sized {
    unsafe fn copy_n(__first: Self, __n: i32, __result: _OutputIterator) -> _OutputIterator;
}

impl<Char: Copy> WriteEscapedChar<Char, u8> for FastJsonStringifier<Char>
where
    Ptr<i8>: CopyN<Ptr<Char>, ()>,
{
    #[inline(always)]
    unsafe fn write_escaped_char(cursor: Ptr<Ptr<Char>>, chars: Ptr<u8>, length: usize) -> usize {
        FastJsonStringifier::<Char>::write_escaped_char(cursor, chars, length)
    }
}

rt::forward!(FastJsonStringifier<u16> as WriteEscapedChar<u16, u16>: write_escaped_char(cursor: Ptr<Ptr<u16>>, chars: Ptr<u16>, length: usize) -> usize = Self::write_escaped_char_u16);

pub unsafe fn can_use_fast_stringifier(
    replacer: DirectHandle<JSAny, Handle<JSAny>>,
    gap: DirectHandle<Object, Handle<Object>>,
) -> bool {
    // TODO(pthier): Support gap on fast-path.
    V8_FLAGS.json_stringify_fast_path.to_value()
        && is_undefined_object(replacer.deref().base)
        && is_undefined_object(gap.deref_object())
}

/// Returns nothing if the fast path can't do it. The caller has to start again
/// with the slow path then: that one calls JavaScript, which shouldn't find the
/// buffers of this function on the stack.
#[inline(never)]
pub unsafe fn fast_json_stringify(
    mut isolate: Ptr<Isolate>,
    object: Handle<JSAny>,
) -> optional_3<MaybeDirectHandle<Object>> {
    let no_gc = DisallowGarbageCollection::new();
    rt::object!(one_byte_stringifier = FastJsonStringifier::<u8>::construct(isolate));
    rt::object!(
        two_byte_stringifier =
            optional::<FastJsonStringifier<u16>, OptionalMoveBaseU16FastJsonStringifier>::construct()
    );
    let mut result = one_byte_stringifier.serialize_object(object.deref(), no_gc.p());
    let mut result_is_one_byte = true;
    if matches!(result, FastJsonStringifierResult::CHANGE_ENCODING) {
        two_byte_stringifier.emplace_with_arg_3::<Isolate, Ptr<Isolate>>(isolate.p());
        result = two_byte_stringifier.arrow_mut().resume_from(one_byte_stringifier, no_gc.p());
        rt::dcheck!(!matches!(result, FastJsonStringifierResult::CHANGE_ENCODING));
        result_is_one_byte = false;
    }
    if matches!(result, FastJsonStringifierResult::SUCCESS) {
        if result_is_one_byte {
            let length = one_byte_stringifier.result_length();
            let mut ret_ = <DirectHandle<SeqOneByteString>>::new();
            if length > String::MAX_LENGTH as usize {
                let isolate_2 = isolate;
                isolate_2.throw(
                    isolate_2.factory().new_invalid_string_length_error().deref_object(),
                    Ptr::null(),
                    false,
                );
                return optional_3::from_value_null_maybe_type(NULL_MAYBE);
            }
            if !isolate
                .factory()
                .new_raw_one_byte_string(length as u32, AllocationType::Young, AllocationHint::new())
                .to_direct_handle_direct_handle_ptr(ret_.p())
            {
                rt::dcheck!(isolate.has_exception());
                return optional_3::from_value_null_maybe_type(NULL_MAYBE);
            }
            one_byte_stringifier.copy_result_to(ret_.get_chars(no_gc));
            return optional_3::<MaybeDirectHandle<Object>>::from_value_seq_one_byte_string(ret_);
        } else {
            // DCHECK(two_byte_stringifier.has_value());
            let one_byte_length = one_byte_stringifier.result_length();
            let two_byte_length = two_byte_stringifier.arrow_mut().result_length();
            let total_length = one_byte_length.wrapping_add(two_byte_length);
            let mut ret_ = <DirectHandle<SeqTwoByteString>>::new();
            if total_length > String::MAX_LENGTH as usize {
                let isolate_2 = isolate;
                isolate_2.throw(
                    isolate_2.factory().new_invalid_string_length_error().deref_object(),
                    Ptr::null(),
                    false,
                );
                return optional_3::from_value_null_maybe_type(NULL_MAYBE);
            }
            if !isolate
                .factory()
                .new_raw_two_byte_string(total_length as u32, AllocationType::Young, AllocationHint::new())
                .to_direct_handle_direct_handle_ptr(ret_.p())
            {
                rt::dcheck!(isolate.has_exception());
                return optional_3::from_value_null_maybe_type(NULL_MAYBE);
            }
            let chars = ret_.get_chars(no_gc);
            if one_byte_length > 0 {
                one_byte_stringifier.copy_result_to(chars);
            }
            rt::dcheck!(two_byte_length > 0);
            two_byte_stringifier.arrow_mut().copy_result_to(chars.add(one_byte_length));
            return optional_3::<MaybeDirectHandle<Object>>::from_value_seq_two_byte_string(ret_);
        }
    } else if matches!(result, FastJsonStringifierResult::UNDEFINED) {
        return optional_3::from_value_handle(isolate.factory().undefined_value());
    } else if matches!(result, FastJsonStringifierResult::SLOW_PATH) {
        // TODO(pthier): Resume instead of restarting.
        return optional_3::from_nullopt_t(NULLOPT);
    }
    rt::dcheck!(matches!(result, FastJsonStringifierResult::EXCEPTION));
    check!(isolate.has_exception(), c"isolate->has_exception()");
    optional_3::from_value(MaybeDirectHandle::<Object>::new())
}

pub unsafe fn json_stringify(
    isolate: Ptr<Isolate>,
    object: Handle<JSAny>,
    replacer: Handle<JSAny>,
    gap: Handle<Object>,
) -> MaybeDirectHandle<Object> {
    if can_use_fast_stringifier(DirectHandle::from_handle(replacer), DirectHandle::from_handle(gap)) {
        let result = fast_json_stringify(isolate, object);
        if result.to_bool() {
            return *result.deref_mut_2();
        }
    }
    rt::object!(stringifier = JsonStringifier::construct(isolate));
    stringifier.stringify(object, replacer, gap)
}

const STRING_LENGTH: usize = core::mem::offset_of!(String, length);

const CHARS: usize = core::mem::offset_of!(SeqOneByteString, flexible_array_member_data);

const PARENT: usize = core::mem::offset_of!(SlicedString, parent);

const OFFSET: usize = core::mem::offset_of!(SlicedString, offset);

const ARRAY_LENGTH: usize = core::mem::offset_of!(JSArray, length);

const FIRST_PROPERTY: usize = core::mem::offset_of!(PropertyArray, flexible_array_member_data);

/// There is space for so many bytes behind the cursor when a key and its value are written: with vectors each may take one block and the punctuation around it.
const SPACE: usize = 4 * BLOCK;

/// Bytes of a record: its index is at 16, and in that of an object the number of descriptors at 18, of properties in the object at 20, their start at 21, and the descriptors are at 24.
const RECORD: usize = size_of::<ContinuationRecord>();

const CHECKED: () = assert!(
    CHARS == STRING_LENGTH + 4
        && INTEGER_SPACE < BLOCK
        && RECORD == 32
        && core::mem::offset_of!(ContinuationRecord, object) == 8
);

const CHECKED_2: () = assert!(
    instance_types::JS_OBJECT_TYPE as u32 > instance_types::LAST_CUSTOM_ELEMENTS_RECEIVER as u32
        && ElementsKind::PACKED_ELEMENTS as u32 == 2
        && ElementsKind::HOLEY_ELEMENTS as u32 == 3
);

/// Why `write_usual` has stopped.
#[derive(Clone, Copy, PartialEq)]
enum Reason {
    /// The stack is empty, or its last record is one of another kind.
    Done,
    /// What comes next is for C++.
    Unusual,
    /// The next value needs `needed` bytes.
    Space,
    /// `value` is a heap number that comes next. Its key is written.
    Number,
    /// A long array gives the isolate a chance to interrupt.
    Interrupt,
}

struct Stop {
    comma: bool,
    needed: usize,
    value: usize,
}

/// Bit i says that character i of a block needs an escape.
#[inline(always)]
unsafe fn escapes(
    block: rt::x86::__m256i,
    quote: rt::x86::__m256i,
    backslash: rt::x86::__m256i,
    last_control: rt::x86::__m256i,
) -> u32 {
    let control = rt::x86::_mm256_cmpeq_epi8(rt::x86::_mm256_min_epu8(block, last_control), block);
    rt::x86::_mm256_movemask_epi8(rt::x86::_mm256_or_si256(
        rt::x86::_mm256_or_si256(
            rt::x86::_mm256_cmpeq_epi8(block, quote),
            rt::x86::_mm256_cmpeq_epi8(block, backslash),
        ),
        control,
    )) as u32
}

/// Copies a key of more than a block, or one at the end of a page.
#[inline(always)]
unsafe fn copy_key(to: *mut u8, chars: usize, length: usize) {
    let from = chars as *const u8;
    let mut i = 0;
    if length <= BLOCK {
        while i < length {
            *to.wrapping_add(i) = *from.wrapping_add(i);
            i = i.wrapping_add(1);
        }
        return;
    }
    let last = length.wrapping_sub(BLOCK);
    while i < last {
        rt::x86::_mm256_storeu_si256(
            to.wrapping_add(i).cast(),
            rt::x86::_mm256_loadu_si256(from.wrapping_add(i).cast()),
        );
        i = i.wrapping_add(BLOCK);
    }
    rt::x86::_mm256_storeu_si256(
        to.wrapping_add(last).cast(),
        rt::x86::_mm256_loadu_si256(from.wrapping_add(last).cast()),
    );
}

/// The same for a string, unless a character needs an escape. Says whether it is copied.
#[inline(always)]
unsafe fn copy_string(
    to: *mut u8,
    chars: usize,
    length: usize,
    quote: rt::x86::__m256i,
    backslash: rt::x86::__m256i,
    last_control: rt::x86::__m256i,
) -> bool {
    let from = chars as *const u8;
    let mut i = 0;
    if length <= BLOCK {
        while i < length {
            let c = *from.wrapping_add(i);
            if c < 0x20 || c == b'"' || c == b'\\' {
                return false;
            }
            *to.wrapping_add(i) = c;
            i = i.wrapping_add(1);
        }
        return true;
    }
    let last = length.wrapping_sub(BLOCK);
    loop {
        let block = rt::x86::_mm256_loadu_si256(from.wrapping_add(i).cast());
        rt::x86::_mm256_storeu_si256(to.wrapping_add(i).cast(), block);
        if escapes(block, quote, backslash, last_control) != 0 {
            return false;
        }
        if i == last {
            return true;
        }
        // The last block may lie over the one before it.
        i = i.wrapping_add(BLOCK).min(last);
    }
}

/// The record on top of the stack. Without one, what is in front of the first.
#[inline(always)]
unsafe fn last_record(this: *mut FastJsonStringifier<u8>) -> *mut ContinuationRecord {
    rt::Pointer::address((*this).stack.end).wrapping_sub(1)
}

/// The last record's index becomes that of the value at `values`, whose key is at `keys`.
#[inline(always)]
unsafe fn set_index(record: *mut ContinuationRecord, keys: usize, values: usize) {
    let index = record.cast::<u8>().wrapping_add(16);
    if keys != 0 {
        let first = *record.cast::<usize>().wrapping_add(3);
        *index.cast::<u16>() = (keys.wrapping_sub(first.wrapping_add(ENTRIES - TAG)) as u32 / ENTRY as u32) as u16;
    } else {
        let first = *record.cast::<usize>().wrapping_add(1);
        *index.cast::<u32>() = (values.wrapping_sub(first.wrapping_add(FIRST - TAG)) >> 2) as u32;
    }
}

/// Goes on with the last record as long as everything is of the usual kind. `stop.comma` is whether the next value needs one before it.
#[inline(never)]
unsafe fn write_usual(this: *mut FastJsonStringifier<u8>, stop: *mut Stop) -> Reason {
    let (quote, backslash, last_control) = (
        rt::x86::_mm256_set1_epi8(b'"' as i8),
        rt::x86::_mm256_set1_epi8(b'\\' as i8),
        rt::x86::_mm256_set1_epi8(0x1f),
    );
    let cage = rt::bit_cast::<_, usize>((*this).initial_jsobject_proto) & CAGE;
    let limit = rt::Pointer::address((*this).buffer.segment_end).wrapping_sub(SPACE);
    let mut cursor = rt::Pointer::address((*this).buffer.cur);
    let mut comma = (*stop).comma as usize;
    let reason;
    'stop: {
        // One turn for each container that is gone on with.
        'record: loop {
            let record = last_record(this);
            if record < rt::Pointer::address((*this).stack.begin) {
                reason = Reason::Done;
                break 'stop;
            }
            let kind = (*record).type_;
            // The next value and the next key, or 0 in an array. `left` values follow each other from there on, and `more` are elsewhere or come later.
            let (mut values, mut keys, mut left, mut more): (usize, usize, usize, usize);
            if kind == ContinuationRecordType::ObjectResume_FastIterable {
                let object = rt::bit_cast::<_, usize>((*record).object);
                let index = ContinuationRecord::object_descriptor_idx_raw(record) as usize;
                let count = ContinuationRecord::object_nof_descriptors_raw(record) as usize;
                let inside = ContinuationRecord::object_in_object_properties_raw(record) as usize;
                keys = rt::bit_cast::<_, usize>(ContinuationRecord::object_descriptors_raw(record))
                    .wrapping_add(ENTRIES - TAG)
                    .wrapping_add(ENTRY.wrapping_mul(index));
                if index < inside {
                    values = object.wrapping_sub(TAG).wrapping_add(
                        (ContinuationRecord::object_in_object_properties_start_raw(record) as usize)
                            .wrapping_add(index)
                            .wrapping_mul(4),
                    );
                    left = count.min(inside).wrapping_sub(index);
                    more = count.wrapping_sub(count.min(inside));
                } else {
                    values = object_at(object, PROPERTIES)
                        .wrapping_add(FIRST_PROPERTY - TAG)
                        .wrapping_add(index.wrapping_sub(inside).wrapping_mul(4));
                    left = count.wrapping_sub(index);
                    more = 0;
                }
            } else if kind == ContinuationRecordType::ArrayResume {
                let index = ContinuationRecord::array_index_raw(record) as usize;
                let count = (ContinuationRecord::array_length_raw(record) as usize).wrapping_sub(index);
                keys = 0;
                values = rt::bit_cast::<_, usize>((*record).object)
                    .wrapping_add(FIRST - TAG)
                    .wrapping_add(index.wrapping_mul(4));
                left = count.min(ARRAY_INTERRUPT_LENGTH as usize);
                more = count.wrapping_sub(left);
            } else {
                reason = Reason::Done;
                break 'stop;
            }
            let budget = (*this).interrupt_budget.wrapping_sub(1);
            if budget == 0 {
                reason = Reason::Unusual;
                break 'stop;
            }
            (*this).interrupt_budget = budget;

            loop {
                if left == 0 {
                    let record = last_record(this);
                    if more != 0 {
                        if keys == 0 {
                            set_index(record, keys, values);
                            reason = Reason::Interrupt;
                            break 'stop;
                        }
                        // The other properties have an array of their own.
                        values = object_at(rt::bit_cast::<_, usize>((*record).object), PROPERTIES)
                            .wrapping_add(FIRST_PROPERTY - TAG);
                        left = more;
                        more = 0;
                        continue;
                    }
                    if cursor > limit {
                        set_index(record, keys, values);
                        (*stop).needed = SPACE;
                        reason = Reason::Space;
                        break 'stop;
                    }
                    *cursor = if keys != 0 { b'}' } else { b']' };
                    cursor = cursor.wrapping_add(1);
                    comma = 1;
                    (*this).stack.end = record.into();
                    continue 'record;
                }
                if cursor > limit {
                    set_index(last_record(this), keys, values);
                    (*stop).needed = SPACE;
                    reason = Reason::Space;
                    break 'stop;
                }
                // Here everything of this value is given up when it turns out not to be a usual one. Lengths aren't read again for that: another thread that writes into the sandbox could change them.
                let start = cursor;
                let value = *(values as *const u32);
                values = values.wrapping_add(4);
                left = left.wrapping_sub(1);
                *cursor = b',';
                if keys != 0 {
                    let key = cage.wrapping_add(*(keys as *const u32) as usize);
                    keys = keys.wrapping_add(ENTRY);
                    if value == crate::static_roots::UndefinedValue {
                        // Such a property is left out.
                        continue;
                    }
                    let length = word(key, STRING_LENGTH) as usize;
                    let chars = key.wrapping_add(CHARS - TAG);
                    if word(key, 0) != crate::static_roots::InternalizedOneByteStringMap
                        || cursor.wrapping_add(length) > limit && length > BLOCK
                    {
                        set_index(last_record(this), keys.wrapping_sub(ENTRY), values.wrapping_sub(4));
                        // An external string is C++'s.
                        (*stop).needed = length.wrapping_add(SPACE);
                        reason = if word(key, 0) != crate::static_roots::InternalizedOneByteStringMap {
                            Reason::Unusual
                        } else {
                            Reason::Space
                        };
                        break 'stop;
                    }
                    cursor = cursor.wrapping_add(comma);
                    *cursor = b'"';
                    cursor = cursor.wrapping_add(1);
                    if length <= BLOCK && is_on_one_page(chars) {
                        copy_block(cursor, chars);
                    } else {
                        copy_key(cursor, chars, length);
                    }
                    cursor = cursor.wrapping_add(length);
                    cursor.cast::<u16>().write_unaligned(u16::from_le_bytes(*b"\":"));
                    cursor = cursor.wrapping_add(2);
                } else {
                    cursor = cursor.wrapping_add(comma);
                }

                if value & TAG as u32 == 0 {
                    cursor = write_integer(cursor, value as i32 >> 1);
                    comma = 1;
                    continue;
                }
                let object = cage.wrapping_add(value as usize);
                let map = cage.wrapping_add(word(object, 0) as usize);
                let kind = *(map.wrapping_add(TYPE_AND_BITS - TAG) as *const u16) as u32;
                let mut string = object;
                let mut offset = 0;
                if kind & (IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK) as u32
                    != (STRING_TAG | SEQ_ONE_BYTE_STRING_TAG) as u32
                {
                    if kind == instance_types::JS_OBJECT_TYPE as u32 {
                        let elements = word(object, ELEMENTS);
                        let last = rt::Pointer::address((*this).stack.end);
                        let descriptors = cage.wrapping_add(word(map, DESCRIPTORS) as usize);
                        let shape = map.wrapping_sub(TAG) as *const Map;
                        let budget = (*this).interrupt_budget.wrapping_sub(1);
                        if !Map::may_have_interesting_properties_raw(shape)
                            && !Map::is_dictionary_map_raw(shape)
                            && (elements == crate::static_roots::EmptyFixedArray
                                || elements == crate::static_roots::EmptySlowElementDictionary)
                            && word(map, PROTOTYPE) == rt::bit_cast::<_, usize>((*this).initial_jsobject_proto) as u32
                            && DescriptorArray::fast_iterable_raw(
                                descriptors.wrapping_sub(TAG) as *const DescriptorArray
                            ) == FastIterableState::JsonFast
                            && last != rt::Pointer::address((*this).stack.end_of_storage)
                            && budget != 0
                        {
                            let count = Map::number_of_own_descriptors_raw(shape) as usize;
                            *cursor = b'{';
                            cursor = cursor.wrapping_add(1);
                            if count == 0 {
                                *cursor = b'}';
                                cursor = cursor.wrapping_add(1);
                                comma = 1;
                                continue;
                            }
                            set_index(last.wrapping_sub(1), keys, values);
                            let start = Map::get_in_object_properties_start_in_words_raw(shape) as usize;
                            let inside = Map::get_in_object_properties_raw(shape) as usize;
                            (*last).type_ = ContinuationRecordType::ObjectResume_FastIterable;
                            *last.cast::<usize>().wrapping_add(1) = object;
                            *last.cast::<u32>().wrapping_add(4) = (count as u32) << 16;
                            *last.cast::<u16>().wrapping_add(10) = (inside | start << 8) as u16;
                            *last.cast::<usize>().wrapping_add(3) = descriptors;
                            (*this).stack.end = last.wrapping_add(1).into();
                            (*this).interrupt_budget = budget;
                            dcheck!(
                                ContinuationRecord::object_nof_descriptors_raw(last) as usize == count
                                    && ContinuationRecord::object_descriptor_idx_raw(last) == 0,
                                c"the record's counts"
                            );
                            dcheck!(
                                ContinuationRecord::object_in_object_properties_raw(last) as usize == inside
                                    && ContinuationRecord::object_in_object_properties_start_raw(last) as usize
                                        == start,
                                c"the record's places"
                            );
                            dcheck!(
                                rt::bit_cast::<_, usize>(ContinuationRecord::object_descriptors_raw(last))
                                    == descriptors,
                                c"the record's descriptors"
                            );
                            comma = 0;
                            keys = descriptors.wrapping_add(ENTRIES - TAG);
                            values = object.wrapping_sub(TAG).wrapping_add(start.wrapping_mul(4));
                            left = count.min(inside);
                            more = count.wrapping_sub(left);
                            continue;
                        }
                    } else if kind == instance_types::HEAP_NUMBER_TYPE as u32 {
                        set_index(last_record(this), keys, values);
                        (*stop).value = object;
                        comma = 1;
                        reason = Reason::Number;
                        break 'stop;
                    } else if kind == instance_types::JS_ARRAY_TYPE as u32 {
                        let shape = map.wrapping_sub(TAG) as *const Map;
                        let elements_kind = Map::elements_kind_raw(shape) as u32;
                        let last = rt::Pointer::address((*this).stack.end);
                        let budget = (*this).interrupt_budget.wrapping_sub(1);
                        // Arrays of small integers, too, and holes are null.
                        if !Map::may_have_interesting_properties_raw(shape)
                            && word(map, PROTOTYPE) == rt::bit_cast::<_, usize>((*this).initial_jsarray_proto) as u32
                            && elements_kind <= ElementsKind::HOLEY_ELEMENTS as u32
                            && (elements_kind & 1 == 0
                                || Protectors::is_no_elements_intact_raw(rt::Pointer::address((*this).isolate)))
                            && last != rt::Pointer::address((*this).stack.end_of_storage)
                            && budget != 0
                        {
                            let count = (word(object, ARRAY_LENGTH) >> 1) as usize;
                            *cursor = b'[';
                            cursor = cursor.wrapping_add(1);
                            if count == 0 {
                                *cursor = b']';
                                cursor = cursor.wrapping_add(1);
                                comma = 1;
                                continue;
                            }
                            set_index(last.wrapping_sub(1), keys, values);
                            let elements = object_at(object, ELEMENTS);
                            (*last).type_ = ContinuationRecordType::ArrayResume;
                            *last.cast::<usize>().wrapping_add(1) = elements;
                            *last.cast::<u64>().wrapping_add(2) = (count as u64) << 32;
                            (*this).stack.end = last.wrapping_add(1).into();
                            (*this).interrupt_budget = budget;
                            dcheck!(
                                ContinuationRecord::array_length_raw(last) as usize == count
                                    && ContinuationRecord::array_index_raw(last) == 0,
                                c"the record's length"
                            );
                            comma = 0;
                            keys = 0;
                            values = elements.wrapping_add(FIRST - TAG);
                            left = count.min(ARRAY_INTERRUPT_LENGTH as usize);
                            more = count.wrapping_sub(left);
                            continue;
                        }
                    } else if value == crate::static_roots::TrueValue {
                        cursor.cast::<u32>().write_unaligned(u32::from_le_bytes(*b"true"));
                        cursor = cursor.wrapping_add(4);
                        comma = 1;
                        continue;
                    } else if value == crate::static_roots::FalseValue {
                        cursor.cast::<u64>().write_unaligned(u64::from_le_bytes(*b"false\0\0\0"));
                        cursor = cursor.wrapping_add(5);
                        comma = 1;
                        continue;
                    } else if value == crate::static_roots::NullValue
                        || value == crate::static_roots::UndefinedValue
                        || value == crate::static_roots::TheHoleValue
                    {
                        // The last two are elements of an array.
                        cursor.cast::<u32>().write_unaligned(u32::from_le_bytes(*b"null"));
                        cursor = cursor.wrapping_add(4);
                        comma = 1;
                        continue;
                    } else if kind == instance_types::SLICED_ONE_BYTE_STRING_TYPE as u32 {
                        string = cage.wrapping_add(word(object, PARENT) as usize);
                        offset = (word(object, OFFSET) >> 1) as usize;
                    }
                    // What is left is a slice of a string as they usually are, or C++'s.
                    if type_of(string) & (IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK) as u32
                        != (STRING_TAG | SEQ_ONE_BYTE_STRING_TAG) as u32
                    {
                        cursor = start;
                        set_index(
                            last_record(this),
                            if keys != 0 { keys.wrapping_sub(ENTRY) } else { 0 },
                            values.wrapping_sub(4),
                        );
                        reason = Reason::Unusual;
                        break 'stop;
                    }
                }

                // A string.
                let length = word(object, STRING_LENGTH) as usize;
                let chars = string.wrapping_add(CHARS - TAG).wrapping_add(offset);
                *cursor = b'"';
                let is_written;
                if length <= BLOCK && is_on_one_page(chars) {
                    let block = rt::x86::_mm256_loadu_si256(chars as *const rt::x86::__m256i);
                    rt::x86::_mm256_storeu_si256(cursor.wrapping_add(1).cast(), block);
                    is_written = escapes(block, quote, backslash, last_control).trailing_zeros() as usize >= length;
                } else if length <= BLOCK || cursor.wrapping_add(length) <= limit {
                    is_written = copy_string(cursor.wrapping_add(1), chars, length, quote, backslash, last_control);
                } else {
                    (*stop).needed =
                        (cursor as usize).wrapping_sub(start as usize).wrapping_add(length).wrapping_add(SPACE);
                    cursor = start;
                    set_index(
                        last_record(this),
                        if keys != 0 { keys.wrapping_sub(ENTRY) } else { 0 },
                        values.wrapping_sub(4),
                    );
                    reason = Reason::Space;
                    break 'stop;
                }
                if !is_written {
                    cursor = start;
                    set_index(
                        last_record(this),
                        if keys != 0 { keys.wrapping_sub(ENTRY) } else { 0 },
                        values.wrapping_sub(4),
                    );
                    reason = Reason::Unusual;
                    break 'stop;
                }
                cursor = cursor.wrapping_add(length).wrapping_add(2);
                *cursor.wrapping_sub(1) = b'"';
                comma = 1;
            }
        }
    }
    (*this).buffer.cur = cursor.into();
    (*stop).comma = comma != 0;
    reason
}

/// C++'s way for the next value of the last record, which is of a usual kind, or for its end. Its result, and SUCCESS also if a container was opened or closed.
#[inline(never)]
unsafe fn write_any(this: *mut FastJsonStringifier<u8>, comma: *mut bool) -> FastJsonStringifierResult {
    let buffer = &raw mut (*this).buffer;
    let budget = (*this).interrupt_budget.wrapping_sub(1);
    (*this).interrupt_budget = budget;
    if budget == 0 {
        let result = FastJsonStringifier::<u8>::handle_interrupt_and_check_cycle_raw(this);
        if result != FastJsonStringifierResult::SUCCESS {
            return result;
        }
        (*this).interrupt_budget = GLOBAL_INTERRUPT_BUDGET;
    }

    let record = last_record(this);
    let container = rt::bit_cast::<_, usize>((*record).object);
    let cage = container & CAGE;
    let is_object = (*record).type_ == ContinuationRecordType::ObjectResume_FastIterable;
    let index = if is_object {
        ContinuationRecord::object_descriptor_idx_raw(record) as usize
    } else {
        ContinuationRecord::array_index_raw(record) as usize
    };
    if index
        == if is_object {
            ContinuationRecord::object_nof_descriptors_raw(record) as usize
        } else {
            ContinuationRecord::array_length_raw(record) as usize
        }
    {
        if !OutBuffer::<u8>::ensure_capacity_raw(buffer, 1) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        append(buffer, if is_object { b"}" } else { b"]" });
        (*this).stack.end = record.into();
        *comma = true;
        return FastJsonStringifierResult::SUCCESS;
    }

    let place = if !is_object {
        container.wrapping_add(FIRST - TAG).wrapping_add(index.wrapping_mul(4))
    } else {
        let inside = ContinuationRecord::object_in_object_properties_raw(record) as usize;
        if index < inside {
            container.wrapping_sub(TAG).wrapping_add(
                (ContinuationRecord::object_in_object_properties_start_raw(record) as usize)
                    .wrapping_add(index)
                    .wrapping_mul(4),
            )
        } else {
            object_at(container, PROPERTIES)
                .wrapping_add(FIRST_PROPERTY - TAG)
                .wrapping_add(index.wrapping_sub(inside).wrapping_mul(4))
        }
    };
    let value = cage.wrapping_add(*(place as *const u32) as usize);

    let (mut key, mut length) = (core::ptr::null::<u8>(), 0usize);
    if is_object {
        let descriptors = rt::bit_cast::<_, usize>(ContinuationRecord::object_descriptors_raw(record));
        let name = cage.wrapping_add(word(descriptors, ENTRIES.wrapping_add(ENTRY.wrapping_mul(index))) as usize);
        length = word(name, STRING_LENGTH) as usize;
        key = if word(name, 0) == crate::static_roots::InternalizedOneByteStringMap {
            name.wrapping_add(CHARS - TAG) as *const u8
        } else {
            ExternalOneByteString::get_chars_raw(name.wrapping_sub(TAG) as *const ExternalOneByteString)
        };
    }
    // The key with its punctuation, and the longest of the short values.
    if !OutBuffer::<u8>::ensure_capacity_raw(buffer, length.wrapping_add(SPACE)) {
        return FastJsonStringifierResult::SLOW_PATH;
    }
    let start = (*buffer).cur;
    if is_object {
        FastJsonStringifier::<u8>::write_simple_key_raw((&raw mut (*buffer).cur).cast(), key, length, *comma);
    } else if *comma {
        append(buffer, b",");
    }

    let next = index.wrapping_add(1);
    let set_next = || {
        if is_object {
            ContinuationRecord::set_object_descriptor_idx_raw(record, next as u16)
        } else {
            ContinuationRecord::set_array_index_raw(record, next as u32)
        }
    };
    let is_smi = value & TAG == 0;
    let map = if is_smi { 0 } else { object_at(value, 0) };
    let kind = if is_smi { 0 } else { word(map, TYPE_AND_BITS) & 0xffff };
    let shape = map.wrapping_sub(TAG) as *const Map;
    let mut result = FastJsonStringifierResult::SUCCESS;
    if is_smi {
        (*buffer).cur = write_integer(rt::Pointer::address((*buffer).cur), value as i32 >> 1).into();
    } else if kind == instance_types::JS_OBJECT_TYPE as u32 {
        let descriptors = cage.wrapping_add(word(map, DESCRIPTORS) as usize);
        if can_fast_serialize_js_object_fast_path_raw(
            rt::bit_cast::<usize, Tagged<JSObject>>(value),
            (*this).initial_jsobject_proto,
            rt::bit_cast::<usize, Tagged<Map>>(map),
            rt::Pointer::address((*this).isolate),
        ) && DescriptorArray::fast_iterable_raw(descriptors.wrapping_sub(TAG) as *const DescriptorArray)
            == FastIterableState::JsonFast
        {
            append(buffer, b"{");
            if Map::number_of_own_descriptors_raw(shape) != 0 {
                set_next();
                FastJsonStringifier::<u8>::push_record_for_fast_object_raw(
                    this,
                    rt::bit_cast(value),
                    rt::bit_cast(map),
                );
                *comma = false;
                return FastJsonStringifierResult::SUCCESS;
            }
            append(buffer, b"}");
        } else {
            result = FastJsonStringifierResult::JS_OBJECT;
        }
    } else if kind == instance_types::JS_ARRAY_TYPE as u32 {
        let elements_kind = Map::elements_kind_raw(shape);
        if !FastJsonStringifier::<u8>::can_fast_serialize_js_array_raw(
            this,
            rt::bit_cast::<usize, Tagged<JSArray>>(value),
            elements_kind,
        ) {
            return FastJsonStringifierResult::SLOW_PATH;
        }
        let count = word(value, ARRAY_LENGTH) >> 1;
        let elements = object_at(value, ELEMENTS);
        if count == 0 {
            append(buffer, b"[]");
        } else if is_object_elements_kind(elements_kind) {
            append(buffer, b"[");
            set_next();
            <SmallVector<ContinuationRecord, 16>>::push_back_raw(
                &raw mut (*this).stack,
                ContinuationRecord::with_index(
                    ContinuationRecordType::ArrayResume,
                    rt::bit_cast::<usize, TaggedUnion<UnionStringFixedArrayBase, TaggedObject>>(elements),
                    0,
                    count,
                ),
            );
            *comma = false;
            return FastJsonStringifierResult::SUCCESS;
        } else {
            result = FastJsonStringifier::<u8>::serialize_numbers_raw(
                this,
                rt::bit_cast::<usize, Tagged<FixedArrayBase>>(elements),
                elements_kind,
                count,
            );
        }
    } else if value as u32 == crate::static_roots::TheHoleValue {
        append(buffer, b"null");
    } else {
        result = FastJsonStringifier::<u8>::try_serialize_simple_object_raw(
            this,
            rt::bit_cast::<usize, TaggedUnion<JSAny, TaggedObject>>(value),
        );
        if result == FastJsonStringifierResult::UNDEFINED {
            if is_object {
                // Such a property is left out.
                (*buffer).cur = start;
                set_next();
                return FastJsonStringifierResult::SUCCESS;
            }
            append(buffer, b"null");
            result = FastJsonStringifierResult::SUCCESS;
        }
    }

    set_next();
    if result == FastJsonStringifierResult::CHANGE_ENCODING {
        <SmallVector<ContinuationRecord, 16>>::push_back_raw(
            &raw mut (*this).stack,
            ContinuationRecord::for_simple_object(rt::bit_cast::<usize, TaggedUnion<JSAny, TaggedObject>>(value)),
        );
    } else if result != FastJsonStringifierResult::SUCCESS {
        (*this).next = rt::bit_cast::<usize, TaggedUnion<JSAny, TaggedObject>>(value);
    }
    *comma = true;
    result
}

/// A few characters, for which there is space.
#[inline(always)]
unsafe fn append<const N: usize>(buffer: *mut OutBuffer<u8>, text: &[u8; N]) {
    let to = rt::Pointer::address((*buffer).cur);
    let mut i = 0;
    while i < N {
        *to.wrapping_add(i) = text[i];
        i += 1;
    }
    (*buffer).cur = to.wrapping_add(N).into();
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/json/json_stringifier.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
