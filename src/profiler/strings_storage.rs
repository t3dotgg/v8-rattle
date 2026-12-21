// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/strings-storage.cc, src/profiler/strings-storage.h

use crate::builtin::__va_list_tag;
use crate::imports::strcmp;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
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
use crate::src::base::strings::{str_n_cpy, vsnprintf};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_string_heap_object, is_symbol_heap_object};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::Union;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::strings::unicode::Utf8;
use crate::src::utils::allocation::{delete_array, new_array};
use rt::{Place as _, Ptr, Text as _};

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
    unsafe fn destroy(this: *mut StringsStorage) { StringsStorage::destroy(&*this) }
}

impl StringsStorage {
    pub unsafe fn strings_match(key1: Ptr<rt::c_void>, key2: Ptr<rt::c_void>) -> bool {
        strcmp(key1.raw() as *const i8, key2.raw() as *const i8) == 0
    }

    pub unsafe fn strings_match_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) -> bool {
        Self::strings_match(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn construct(&self, string_limit: u32) {
        self.names.construct(
            Some(Self::strings_match_plain),
            DEFAULT_HASH_MAP_CAPACITY,
            rt::zeroed!(DefaultAllocationPolicy),
        );
        self.mutex.construct();
        self.m().string_size = 0;
        self.m().string_limit = string_limit;
    }

    pub unsafe fn destroy(&self) {
        let mut p = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::start(&self.names);
        while !p.is_null() {
            delete_array::<i8>(p.key.cast());
            p = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::next(&self.names, p);
        }
        self.mutex.destroy();
        self.names.destroy();
    }

    /// Copies the given c-string and stores it, returning the stored copy, or just
    /// returns the existing string in storage if it already exists.
    pub unsafe fn get_copy(&self, src: Ptr<i8>) -> Ptr<i8> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let len = rt::strlen(src) as i32;
        let entry = self.get_entry(src, len as usize);
        if entry.value.is_null() {
            rt::object!(mut dst = UniqueArray::<i8>::new_for_overwrite(len.wrapping_add(1) as usize));
            str_n_cpy(dst.as_span(), src, len as u32);
            *dst.index(len as usize).m() = 0;
            entry.m().key = Ptr::to(&mut rt::scoped(dst.release_data()).0).release().cast();
            self.m().string_size = self.string_size.wrapping_add(len as usize);
        }
        entry.m().value = Ptr::new((entry.value.raw() as usize).wrapping_add(1) as *mut rt::c_void);
        entry.key.cast()
    }

    /// Copies the given AstRawString into UTF-8 representation and stores it,
    /// returning the stored copy, or just returns the existing string in storage
    /// if it already exists.
    pub unsafe fn get_copy_ast_raw_string(&self, src: Ptr<AstRawString>) -> Ptr<i8> {
        if src.is_null() || src.is_empty() {
            return Ptr::new(rt::EMPTY.as_ptr());
        }
        let capacity = (src.length() as u32).wrapping_mul(Utf8::MAX_ENCODED_SIZE) as usize;
        rt::object!(SmallVector<i8, 128>, utf8_buffer = <SmallVector<i8, 128>>::construct());
        utf8_buffer.resize_no_init(capacity + 1);
        let bytes_written: usize = if src.is_one_byte() {
            // Characters in 0x80..0xFF need to be expanded to two bytes in UTF-8.
            Utf8::encode_vector_u8(
                Vector::with_data(src.raw_data(), src.length() as usize),
                utf8_buffer.data_mut(),
                capacity,
                /* write_null= */ false,
                /* replace_invalid_utf8= */ true,
            )
            .bytes_written
        } else {
            Utf8::encode_vector_u16(
                Vector::with_data(src.raw_data().cast(), src.length() as usize),
                utf8_buffer.data_mut(),
                capacity,
                /* write_null= */ false,
                /* replace_invalid_utf8= */ true,
            )
            .bytes_written
        };
        *utf8_buffer.index_mut(bytes_written).m() = 0;
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let entry = self.get_entry(utf8_buffer.data_mut(), bytes_written);
        if entry.value.is_null() {
            rt::object!(mut dst = UniqueArray::<i8>::new_for_overwrite(bytes_written.wrapping_add(1)));
            str_n_cpy(dst.as_span(), utf8_buffer.data_mut(), checked_cast_u32_usize(bytes_written));
            *dst.index(bytes_written).m() = 0;
            entry.m().key = Ptr::to(&mut rt::scoped(dst.release_data()).0).release().cast();
            self.m().string_size = self.string_size.wrapping_add(bytes_written);
        }
        entry.m().value = Ptr::new((entry.value.raw() as usize).wrapping_add(1) as *mut rt::c_void);
        entry.key.cast()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a formatted string, de-duplicated via the storage.
    pub unsafe fn get_formatted(&self, format: Ptr<i8>, va_: rt::Varargs) -> Ptr<i8> {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(args.p().cast::<rt::VaList>(), va_);
        let result = self.get_v_formatted(format, args.p().cast());
        result
    }

    /// Adds the string to storage and returns it, or if a matching string exists
    /// in the storage, deletes str and returns the matching string instead.
    pub unsafe fn add_or_dispose_string(&self, str_: Ptr<i8>, len: usize) -> Ptr<i8> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let entry = self.get_entry(str_, len);
        if entry.value.is_null() {
            // New entry added.
            entry.m().key = str_.cast();
            self.m().string_size = self.string_size.wrapping_add(len);
        } else {
            delete_array(str_);
        }
        entry.m().value = Ptr::new((entry.value.raw() as usize).wrapping_add(1) as *mut rt::c_void);
        entry.key.cast()
    }

    pub unsafe fn get_v_formatted(&self, format: Ptr<i8>, args: Ptr<__va_list_tag>) -> Ptr<i8> {
        rt::object!(mut str_ = UniqueArray::<i8>::new_for_overwrite(4096));
        let len = vsnprintf(str_.as_span(), format, args);
        let str_len: usize = if len == -1 { rt::strlen(str_.begin()) } else { len as usize };
        self.add_or_dispose_string(Ptr::to(&mut rt::scoped(str_.release_data()).0).release(), str_len)
    }

    pub unsafe fn get_symbol(&self, sym: Tagged<Symbol>) -> Ptr<i8> {
        if !is_string_heap_object(sym.description().base) {
            return c"<symbol>".p();
        }
        let description = cast::<String, Union<String, Undefined>, _, Tagged<String>>(sym.description());
        let length = self.get_trimmed_length(description.length());
        let mut data_length: usize = 0;
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            data = description.to_c_string_u32(0, length, data_length.p())
        );
        if sym.is_any_private_name() {
            return self.add_or_dispose_string(data.release(), data_length);
        }
        let str_length: usize = 8usize.wrapping_add(data_length).wrapping_add(1).wrapping_add(1);
        let str_result = new_array::<i8>(str_length);
        rt::snprintf(str_result, str_length, c"<symbol %s>".p(), rt::va!(data.get()));
        self.add_or_dispose_string(str_result, str_length.wrapping_sub(1))
    }

    /// Returns a stored string resulting from name, or "<symbol>" for a symbol.
    pub unsafe fn get_name(&self, name: Tagged<Name>) -> Ptr<i8> {
        if is_string_heap_object(name.base) {
            let str_ = cast::<String, Name, _, Tagged<String>>(name);
            let length = self.get_trimmed_length(str_.length());
            let mut data_length: usize = 0;
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                data = str_.to_c_string_u32(0, length, data_length.p())
            );
            return self.add_or_dispose_string(data.release(), data_length);
        } else if is_symbol_heap_object(name.base) {
            return self.get_symbol(cast::<Symbol, Name, _, _>(name));
        }
        Ptr::new(rt::EMPTY.as_ptr())
    }

    /// Returns a stored string resulting from string without truncation.
    pub unsafe fn get_untruncated(&self, string: Tagged<String>) -> Ptr<i8> {
        let mut data_length: usize = 0;
        rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, data = string.to_c_string(data_length.p()));
        self.add_or_dispose_string(data.release(), data_length)
    }

    /// Returns the string representation of the int from the store.
    pub unsafe fn get_name_i32(&self, index: i32) -> Ptr<i8> { self.get_formatted(c"%d".p(), rt::va!(index)) }

    /// Appends string resulting from name to prefix, then returns the stored
    /// result.
    pub unsafe fn get_cons_name(&self, prefix: Ptr<i8>, name: Tagged<Name>) -> Ptr<i8> {
        if is_string_heap_object(name.base) {
            let str_ = cast::<String, Name, _, Tagged<String>>(name);
            let length = self.get_trimmed_length(str_.length());
            let mut data_length: usize = 0;
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                data = str_.to_c_string_u32(0, length, data_length.p())
            );
            let cons_length = data_length.wrapping_add(rt::strlen(prefix)).wrapping_add(1);
            let cons_result = new_array::<i8>(cons_length);
            rt::snprintf(cons_result, cons_length, c"%s%s".p(), rt::va!(prefix, data.get()));
            return self.add_or_dispose_string(cons_result, cons_length.wrapping_sub(1));
        } else if is_symbol_heap_object(name.base) {
            return self.get_symbol(cast::<Symbol, Name, _, _>(name));
        }
        Ptr::new(rt::EMPTY.as_ptr())
    }

    /// Returns true if the string has to be truncated in the store.
    pub unsafe fn needs_truncation(&self, length: u32) -> bool { length > self.get_trimmed_length(length) }

    pub unsafe fn get_trimmed_length(&self, length: u32) -> u32 {
        if self.string_limit == 0 {
            return length;
        }
        self.string_limit.min(length)
    }
}

#[inline]
pub unsafe fn compute_string_hash(str_: Ptr<i8>, len: usize) -> u32 {
    let raw_hash_field = rotate_left32(
        StringHasher::hash_sequential_string_i8(str_, checked_cast_u32_usize(len), HashSeed::default(), Ptr::null()),
        2,
    );
    BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(raw_hash_field)
}

impl StringsStorage {
    /// Reduces the refcount of the given string, freeing it if no other
    /// references are made to it. Returns true if the string was successfully
    /// unref'd, or false if the string was not present in the table.
    pub unsafe fn release(&self, str_: Ptr<i8>) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let len: usize = rt::strlen(str_);
        let hash = compute_string_hash(str_, len);
        let entry = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::lookup(
            &self.names,
            Ptr::to(&mut str_.cast()),
            hash,
        );
        // If an entry wasn't found or the address of the found entry doesn't match
        // the one passed in, this string wasn't managed by this StringsStorage
        // instance (i.e. a constant). Ignore this.
        if entry.is_null() || entry.key != str_.cast() {
            return false;
        }
        rt::dcheck!(!entry.value.is_null());
        entry.m().value = Ptr::new((entry.value.raw() as usize).wrapping_sub(1) as *mut rt::c_void);
        if entry.value.is_null() {
            self.m().string_size = self.string_size.wrapping_sub(len);
            TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::remove_key(
                &self.names,
                Ptr::to(&mut str_.cast()),
                hash,
            );
            delete_array(str_);
        }
        true
    }

    /// Returns the number of strings in the store.
    pub unsafe fn get_string_count_for_testing(&self) -> usize {
        TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::occupancy(&self.names) as usize
    }

    /// Returns the size of strings in the store
    pub unsafe fn get_string_size(&self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.string_size
    }

    pub unsafe fn get_entry(
        &self,
        str_: Ptr<i8>,
        len: usize,
    ) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
        let hash = compute_string_hash(str_, len);
        TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::lookup_or_insert(
            &self.names,
            Ptr::to(&mut str_.cast()),
            hash,
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/strings_storage.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
