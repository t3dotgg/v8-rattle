// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/strings-storage.cc, src/profiler/strings-storage.h

use crate::builtin::__va_list_tag;
use crate::imports::strcmp;
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::UniquePtrArray_2;
use crate::lib::optional::optional;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::bit_field::{BIT_FIELD_MASK_2, BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::bits::rotate_left32;
use crate::src::base::hashmap::{
    CustomMatcherHashMap, DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy,
    TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy,
};
use crate::src::base::hashmap_entry::TemplateHashMapEntry;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::{str_n_cpy, vsn_print_f};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::ConstVector;
use crate::src::copies::base::small_vector::INLINE_SIZE_128;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_string_heap_object, is_symbol_heap_object};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::strings::unicode::Utf8;
use crate::src::utils::allocation::{delete_array, delete_array_const, new_array};

/// Provides a storage of strings allocated in C++ heap, to hold them
/// forever, even if they disappear from JS heap or external storage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorage {
    pub names: CustomMatcherHashMap,
    pub mutex: Mutex,
    pub string_size: usize,
    pub string_limit: u32,
}

impl rt::Destroy for StringsStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringsStorage) { StringsStorage::destroy(this) }
}

impl StringsStorage {
    pub unsafe fn strings_match(key1: *mut rt::c_void, key2: *mut rt::c_void) -> bool {
        strcmp(key1 as *const i8, key2 as *const i8) == 0
    }

    pub unsafe fn construct(this: *mut Self, string_limit: u32) {
        CustomMatcherHashMap::construct(
            &raw mut (*this).names,
            Some(Self::strings_match),
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        Mutex::construct(&raw mut (*this).mutex);
        (*this).string_size = 0;
        (*this).string_limit = string_limit;
    }

    pub unsafe fn destroy(this: *mut Self) {
        let mut p = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::start(
            &raw const (*this).names.base,
        );
        while !p.is_null() {
            delete_array_const::<i8>((*p).key as *const i8);
            p = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::next(
                &raw const (*this).names.base,
                p,
            );
        }
        Mutex::destroy(&raw mut (*this).mutex);
        CustomMatcherHashMap::destroy(&raw mut (*this).names);
    }
}

rt::forward!(StringsStorage as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl StringsStorage {
    /// Copies the given c-string and stores it, returning the stored copy, or just
    /// returns the existing string in storage if it already exists.
    pub unsafe fn get_copy(this: *mut Self, src: *const i8) -> *const i8 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let len = rt::strlen(src) as i32;
        let entry = Self::get_entry(this, src, len as usize);
        if (*entry).value.is_null() {
            let mut dst = rt::room!(UniqueArray<i8>);
            <UniqueArray<i8>>::new_for_overwrite(&raw mut dst, len.wrapping_add(1) as usize);
            let _dst = rt::guard(&raw mut dst);
            str_n_cpy(<UniqueArray<i8>>::as_span(&raw const dst), src, len as u32);
            *<UniqueArray<i8>>::index(&raw const dst, len as usize) = 0;
            (*entry).key = UniquePtrArray_2::<[i8; 0], *mut i8>::release(
                &mut rt::scoped(<UniqueArray<i8>>::release_data(&raw mut dst)).0,
            ) as *mut rt::c_void;
            (*this).string_size = (*this).string_size.wrapping_add(len as usize);
        }
        (*entry).value = ((*entry).value as usize).wrapping_add(1) as *mut rt::c_void;
        (*entry).key as *const i8
    }

    /// Copies the given AstRawString into UTF-8 representation and stores it,
    /// returning the stored copy, or just returns the existing string in storage
    /// if it already exists.
    pub unsafe fn get_copy_ast_raw_string(this: *mut Self, src: *const AstRawString) -> *const i8 {
        if src.is_null() || AstRawString::is_empty(src) {
            return rt::EMPTY.as_ptr();
        }
        let capacity = (AstRawString::length(src) as u32).wrapping_mul(Utf8::MAX_ENCODED_SIZE) as usize;
        rt::object!(SmallVector<i8, 128>, utf8_buffer = <SmallVector<i8, 128>>::construct::<{ INLINE_SIZE_128 }>());
        <SmallVector<i8, 128>>::resize_no_init(utf8_buffer, capacity + 1);
        let bytes_written: usize = if AstRawString::is_one_byte(src) {
            // Characters in 0x80..0xFF need to be expanded to two bytes in UTF-8.
            Utf8::encode_vector_u8(
                ConstVector::<u8>::with_data(AstRawString::raw_data(src), AstRawString::length(src) as usize),
                <SmallVector<i8, 128>>::data_mut(utf8_buffer),
                capacity,
                /* write_null= */ false,
                /* replace_invalid_utf8= */ true,
            )
            .bytes_written
        } else {
            Utf8::encode_vector_u16(
                ConstVector::<u16>::with_data(
                    AstRawString::raw_data(src) as *const u16,
                    AstRawString::length(src) as usize,
                ),
                <SmallVector<i8, 128>>::data_mut(utf8_buffer),
                capacity,
                /* write_null= */ false,
                /* replace_invalid_utf8= */ true,
            )
            .bytes_written
        };
        *<SmallVector<i8, 128>>::index_mut(utf8_buffer, bytes_written) = 0;
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let entry = Self::get_entry(this, <SmallVector<i8, 128>>::data_mut(utf8_buffer), bytes_written);
        if (*entry).value.is_null() {
            let mut dst = rt::room!(UniqueArray<i8>);
            <UniqueArray<i8>>::new_for_overwrite(&raw mut dst, bytes_written.wrapping_add(1));
            let _dst = rt::guard(&raw mut dst);
            str_n_cpy(
                <UniqueArray<i8>>::as_span(&raw const dst),
                <SmallVector<i8, 128>>::data_mut(utf8_buffer),
                checked_cast_u32_usize(bytes_written),
            );
            *<UniqueArray<i8>>::index(&raw const dst, bytes_written) = 0;
            (*entry).key = UniquePtrArray_2::<[i8; 0], *mut i8>::release(
                &mut rt::scoped(<UniqueArray<i8>>::release_data(&raw mut dst)).0,
            ) as *mut rt::c_void;
            (*this).string_size = (*this).string_size.wrapping_add(bytes_written);
        }
        (*entry).value = ((*entry).value as usize).wrapping_add(1) as *mut rt::c_void;
        (*entry).key as *const i8
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a formatted string, de-duplicated via the storage.
    pub unsafe fn get_formatted(this: *mut Self, format: *const i8, va_: rt::Varargs) -> *const i8 {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        let result = Self::get_v_formatted(this, format, &raw mut args as *mut __va_list_tag);
        result
    }

    /// Adds the string to storage and returns it, or if a matching string exists
    /// in the storage, deletes str and returns the matching string instead.
    pub unsafe fn add_or_dispose_string(this: *mut Self, str_: *mut i8, len: usize) -> *const i8 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let entry = Self::get_entry(this, str_, len);
        if (*entry).value.is_null() {
            // New entry added.
            (*entry).key = str_ as *mut rt::c_void;
            (*this).string_size = (*this).string_size.wrapping_add(len);
        } else {
            delete_array::<i8>(str_);
        }
        (*entry).value = ((*entry).value as usize).wrapping_add(1) as *mut rt::c_void;
        (*entry).key as *const i8
    }

    pub unsafe fn get_v_formatted(this: *mut Self, format: *const i8, args: *mut __va_list_tag) -> *const i8 {
        let mut str_ = rt::room!(UniqueArray<i8>);
        <UniqueArray<i8>>::new_for_overwrite(&raw mut str_, 4096);
        let _str = rt::guard(&raw mut str_);
        let len = vsn_print_f(<UniqueArray<i8>>::as_span(&raw const str_), format, args);
        let str_len: usize =
            if len == -1 { rt::strlen(<UniqueArray<i8>>::begin(&raw const str_)) } else { len as usize };
        Self::add_or_dispose_string(
            this,
            UniquePtrArray_2::<[i8; 0], *mut i8>::release(
                &mut rt::scoped(<UniqueArray<i8>>::release_data(&raw mut str_)).0,
            ),
            str_len,
        )
    }

    pub unsafe fn get_symbol(this: *mut Self, sym: Tagged<Symbol>) -> *const i8 {
        if !is_string_heap_object(Symbol::description(sym.arrow()).base) {
            return c"<symbol>".as_ptr();
        }
        let description = cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
            Symbol::description(sym.arrow()),
        );
        let length = Self::get_trimmed_length(this, String::length(description.arrow()));
        let mut data_length: usize = 0;
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, data = String::to_c_string_u32(description.arrow(), 0, length, &raw mut data_length));
        if Symbol::is_any_private_name(sym.arrow()) {
            return Self::add_or_dispose_string(
                this,
                UniquePtrArray_2::<[i8; 0], *mut i8>::release(&raw mut data),
                data_length,
            );
        }
        let str_length: usize = 8usize.wrapping_add(data_length).wrapping_add(1).wrapping_add(1);
        let str_result = new_array::<i8>(str_length);
        rt::snprintf(str_result, str_length, c"<symbol %s>".as_ptr(), rt::va!(data.get()));
        Self::add_or_dispose_string(this, str_result, str_length.wrapping_sub(1))
    }

    /// Returns a stored string resulting from name, or "<symbol>" for a symbol.
    pub unsafe fn get_name(this: *mut Self, name: Tagged<Name>) -> *const i8 {
        if is_string_heap_object(name.base) {
            let str_ = cast::<Tagged<Name>, Tagged<String>, String, Name>(name);
            let length = Self::get_trimmed_length(this, String::length(str_.arrow()));
            let mut data_length: usize = 0;
            rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, data = String::to_c_string_u32(str_.arrow(), 0, length, &raw mut data_length));
            return Self::add_or_dispose_string(
                this,
                UniquePtrArray_2::<[i8; 0], *mut i8>::release(&raw mut data),
                data_length,
            );
        } else if is_symbol_heap_object(name.base) {
            return Self::get_symbol(this, cast::<Tagged<Name>, Tagged<Symbol>, Symbol, Name>(name));
        }
        rt::EMPTY.as_ptr()
    }

    /// Returns a stored string resulting from string without truncation.
    pub unsafe fn get_untruncated(this: *mut Self, string: Tagged<String>) -> *const i8 {
        let mut data_length: usize = 0;
        rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, data = String::to_c_string(string.arrow(), &raw mut data_length));
        Self::add_or_dispose_string(this, UniquePtrArray_2::<[i8; 0], *mut i8>::release(&raw mut data), data_length)
    }

    /// Returns the string representation of the int from the store.
    pub unsafe fn get_name_i32(this: *mut Self, index: i32) -> *const i8 {
        Self::get_formatted(this, c"%d".as_ptr(), rt::va!(index))
    }

    /// Appends string resulting from name to prefix, then returns the stored
    /// result.
    pub unsafe fn get_cons_name(this: *mut Self, prefix: *const i8, name: Tagged<Name>) -> *const i8 {
        if is_string_heap_object(name.base) {
            let str_ = cast::<Tagged<Name>, Tagged<String>, String, Name>(name);
            let length = Self::get_trimmed_length(this, String::length(str_.arrow()));
            let mut data_length: usize = 0;
            rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, data = String::to_c_string_u32(str_.arrow(), 0, length, &raw mut data_length));
            let cons_length = data_length.wrapping_add(rt::strlen(prefix)).wrapping_add(1);
            let cons_result = new_array::<i8>(cons_length);
            rt::snprintf(cons_result, cons_length, c"%s%s".as_ptr(), rt::va!(prefix, data.get()));
            return Self::add_or_dispose_string(this, cons_result, cons_length.wrapping_sub(1));
        } else if is_symbol_heap_object(name.base) {
            return Self::get_symbol(this, cast::<Tagged<Name>, Tagged<Symbol>, Symbol, Name>(name));
        }
        rt::EMPTY.as_ptr()
    }

    /// Returns true if the string has to be truncated in the store.
    pub unsafe fn needs_truncation(this: *const Self, length: u32) -> bool {
        length > Self::get_trimmed_length(this, length)
    }

    pub unsafe fn get_trimmed_length(this: *const Self, length: u32) -> u32 {
        if (*this).string_limit == 0 {
            return length;
        }
        (*this).string_limit.min(length)
    }
}

#[inline]
pub unsafe fn compute_string_hash(str_: *const i8, len: usize) -> u32 {
    let raw_hash_field = rotate_left32(
        StringHasher::hash_sequential_string_i8(
            str_,
            checked_cast_u32_usize(len),
            HashSeed::default(),
            std::ptr::null_mut::<optional<bool>>(),
        ),
        2,
    );
    BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(raw_hash_field)
}

impl StringsStorage {
    /// Reduces the refcount of the given string, freeing it if no other
    /// references are made to it. Returns true if the string was successfully
    /// unref'd, or false if the string was not present in the table.
    pub unsafe fn release(this: *mut Self, str_: *const i8) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let len: usize = rt::strlen(str_);
        let hash = compute_string_hash(str_, len);
        let entry = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::lookup(
            &raw const (*this).names.base,
            &(str_ as *mut rt::c_void),
            hash,
        );
        // If an entry wasn't found or the address of the found entry doesn't match
        // the one passed in, this string wasn't managed by this StringsStorage
        // instance (i.e. a constant). Ignore this.
        if entry.is_null() || (*entry).key as *const rt::c_void != str_ as *const rt::c_void {
            return false;
        }
        (*entry).value = ((*entry).value as usize).wrapping_sub(1) as *mut rt::c_void;
        if (*entry).value.is_null() {
            (*this).string_size = (*this).string_size.wrapping_sub(len);
            TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::remove_key(
                &raw mut (*this).names.base,
                &(str_ as *mut rt::c_void),
                hash,
            );
            delete_array_const::<i8>(str_);
        }
        true
    }

    /// Returns the number of strings in the store.
    pub unsafe fn get_string_count_for_testing(this: *const Self) -> usize {
        TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::occupancy(
            &raw const (*this).names.base,
        ) as usize
    }

    /// Returns the size of strings in the store
    pub unsafe fn get_string_size(this: *mut Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        (*this).string_size
    }

    pub unsafe fn get_entry(
        this: *mut Self,
        str_: *const i8,
        len: usize,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        let hash = compute_string_hash(str_, len);
        TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::lookup_or_insert(
            &raw mut (*this).names.base,
            &(str_ as *mut rt::c_void),
            hash,
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/strings_storage.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
