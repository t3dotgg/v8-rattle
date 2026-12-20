// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/strings-storage.cc, src/profiler/strings-storage.h

use crate::builtin::__va_list_tag;
use crate::imports::strcmp;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::bit_field::{BitField_u32_2_30, base_kMask_faa4e, base_kShift_e82a8};
use crate::src::base::bits::RotateLeft32;
use crate::src::base::hashmap::{
    CustomMatcherTemplateHashMapImpl, DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_97a1,
    TemplateHashMapImpl_void_ptr_97a1_Impl, kDefaultHashMapCapacity,
};
use crate::src::base::hashmap_entry::TemplateHashMapEntry;
use crate::src::base::numerics::safe_conversions::checked_cast_u32_CheckOnFailure_usize;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::small_vector::{SmallVector_i8_128, base_kInlineSize_2d434};
use crate::src::base::strings::{StrNCpy, VSNPrintF};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1};
use crate::src::objects::heap_object::{IsString_Tagged_HeapObject, IsSymbol_Tagged_HeapObject};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::strings::unicode::Utf8;
use crate::src::utils::allocation::{NewArray, internal_DeleteArray_T_63_a7703, internal_DeleteArray_T_63_f1433};

impl StringsStorage {
    pub unsafe fn StringsMatch(key1: *mut rt::c_void, key2: *mut rt::c_void) -> bool {
        strcmp(key1 as *const i8, key2 as *const i8) == 0
    }

    pub unsafe fn ctor(this: *mut Self, string_limit: u32) {
        CustomMatcherTemplateHashMapImpl::<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_97a1_Impl>::ctor_DefaultAllocationPolicy(&raw mut (*this).names_, Some(Self::StringsMatch), kDefaultHashMapCapacity, rt::zeroed!(DefaultAllocationPolicy));
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).string_size_ = 0;
        (*this).string_limit_ = string_limit;
    }

    pub unsafe fn dtor(this: *mut Self) {
        let mut p = TemplateHashMapImpl_void_ptr_97a1::base_Start_const_fff4b(&raw const (*this).names_.base);
        while !p.is_null() {
            internal_DeleteArray_T_63_a7703::<i8>((*p).key as *const i8);
            p = TemplateHashMapImpl_void_ptr_97a1::base_Next_TemplateHashMapEntry_void_ptr_void_ptr_ptr_cons_c9a6b(
                &raw const (*this).names_.base,
                p,
            );
        }
        Mutex::dtor(&raw mut (*this).mutex_);
        CustomMatcherTemplateHashMapImpl::<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_97a1_Impl>::dtor(
            &raw mut (*this).names_,
        );
    }

    /// Copies the given c-string and stores it, returning the stored copy, or just
    /// returns the existing string in storage if it already exists.
    pub unsafe fn GetCopy(this: *mut Self, src: *const i8) -> *const i8 {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let len = rt::strlen(src) as i32;
        let entry = Self::GetEntry(this, src, len as usize);
        if (*entry).value.is_null() {
            let mut dst = rt::room!(UniqueArray<i8, *mut i8>);
            UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(&raw mut dst, len.wrapping_add(1) as usize);
            let _dst = rt::guard(&raw mut dst);
            StrNCpy(UniqueArray::<i8, *mut i8>::base_as_span_const_05b4d(&raw const dst), src, len as u32);
            *UniqueArray::<i8, *mut i8>::base_op_index_usize_const_9276d(&raw const dst, len as usize) = 0;
            (*entry).key = unique_ptr_i8_array::__Cr_release_abd2b(
                &mut rt::scoped(UniqueArray::<i8, *mut i8>::base_ReleaseData_a075d(&raw mut dst)).0,
            ) as *mut rt::c_void;
            (*this).string_size_ = (*this).string_size_.wrapping_add(len as usize);
        }
        (*entry).value = ((*entry).value as usize).wrapping_add(1) as *mut rt::c_void;
        (*entry).key as *const i8
    }

    /// Copies the given AstRawString into UTF-8 representation and stores it,
    /// returning the stored copy, or just returns the existing string in storage
    /// if it already exists.
    pub unsafe fn GetCopy_AstRawString_ptr(this: *mut Self, src: *const AstRawString) -> *const i8 {
        if src.is_null() || AstRawString::IsEmpty(src) {
            return rt::EMPTY.as_ptr();
        }
        let capacity = (AstRawString::length(src) as u32).wrapping_mul(Utf8::kMaxEncodedSize) as usize;
        rt::local!(utf8_buffer, SmallVector_i8_128);
        SmallVector_i8_128::ctor::<{ base_kInlineSize_2d434 }>(utf8_buffer);
        let _utf8_buffer = rt::guard(utf8_buffer);
        SmallVector_i8_128::resize_no_init(utf8_buffer, capacity.wrapping_add(1));
        let bytes_written: usize = if AstRawString::is_one_byte(src) {
            // Characters in 0x80..0xFF need to be expanded to two bytes in UTF-8.
            Utf8::Encode_u8(
                base_Vector_d161b::<u8>::new_T_usize(AstRawString::raw_data(src), AstRawString::length(src) as usize),
                SmallVector_i8_128::data(utf8_buffer),
                capacity,
                /* write_null= */ false,
                /* replace_invalid_utf8= */ true,
            )
            .bytes_written
        } else {
            Utf8::Encode_u16(
                base_Vector_d161b::<u16>::new_T_usize(
                    AstRawString::raw_data(src) as *const u16,
                    AstRawString::length(src) as usize,
                ),
                SmallVector_i8_128::data(utf8_buffer),
                capacity,
                /* write_null= */ false,
                /* replace_invalid_utf8= */ true,
            )
            .bytes_written
        };
        *SmallVector_i8_128::op_index(utf8_buffer, bytes_written) = 0;
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let entry = Self::GetEntry(this, SmallVector_i8_128::data(utf8_buffer), bytes_written);
        if (*entry).value.is_null() {
            let mut dst = rt::room!(UniqueArray<i8, *mut i8>);
            UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(&raw mut dst, bytes_written.wrapping_add(1));
            let _dst = rt::guard(&raw mut dst);
            StrNCpy(
                UniqueArray::<i8, *mut i8>::base_as_span_const_05b4d(&raw const dst),
                SmallVector_i8_128::data(utf8_buffer),
                checked_cast_u32_CheckOnFailure_usize(bytes_written),
            );
            *UniqueArray::<i8, *mut i8>::base_op_index_usize_const_9276d(&raw const dst, bytes_written) = 0;
            (*entry).key = unique_ptr_i8_array::__Cr_release_abd2b(
                &mut rt::scoped(UniqueArray::<i8, *mut i8>::base_ReleaseData_a075d(&raw mut dst)).0,
            ) as *mut rt::c_void;
            (*this).string_size_ = (*this).string_size_.wrapping_add(bytes_written);
        }
        (*entry).value = ((*entry).value as usize).wrapping_add(1) as *mut rt::c_void;
        (*entry).key as *const i8
    }

    /// Returns a formatted string, de-duplicated via the storage.
    pub unsafe fn GetFormatted(this: *mut Self, format: *const i8, va_: rt::Varargs) -> *const i8 {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        let result = Self::GetVFormatted(this, format, &raw mut args as *mut __va_list_tag);
        result
    }

    /// Adds the string to storage and returns it, or if a matching string exists
    /// in the storage, deletes str and returns the matching string instead.
    pub unsafe fn AddOrDisposeString(this: *mut Self, str_: *mut i8, len: usize) -> *const i8 {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let entry = Self::GetEntry(this, str_, len);
        if (*entry).value.is_null() {
            // New entry added.
            (*entry).key = str_ as *mut rt::c_void;
            (*this).string_size_ = (*this).string_size_.wrapping_add(len);
        } else {
            internal_DeleteArray_T_63_f1433::<i8>(str_);
        }
        (*entry).value = ((*entry).value as usize).wrapping_add(1) as *mut rt::c_void;
        (*entry).key as *const i8
    }

    pub unsafe fn GetVFormatted(this: *mut Self, format: *const i8, args: *mut __va_list_tag) -> *const i8 {
        let mut str_ = rt::room!(UniqueArray<i8, *mut i8>);
        UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(&raw mut str_, 4096);
        let _str = rt::guard(&raw mut str_);
        let len = VSNPrintF(UniqueArray::<i8, *mut i8>::base_as_span_const_05b4d(&raw const str_), format, args);
        let str_len: usize =
            if len == -1 { rt::strlen(UniqueArray::<i8, *mut i8>::begin(&raw const str_)) } else { len as usize };
        Self::AddOrDisposeString(
            this,
            unique_ptr_i8_array::__Cr_release_abd2b(
                &mut rt::scoped(UniqueArray::<i8, *mut i8>::base_ReleaseData_a075d(&raw mut str_)).0,
            ),
            str_len,
        )
    }

    pub unsafe fn GetSymbol(this: *mut Self, sym: internal_Tagged_c3d49<Symbol, Tagged_HeapObject>) -> *const i8 {
        if !IsString_Tagged_HeapObject(Symbol::description(sym.op_arrow()).base) {
            return c"<symbol>".as_ptr();
        }
        let description = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
            Symbol::description(sym.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let length = Self::GetTrimmedLength(this, String_::length(description.op_arrow()));
        let mut data_length: usize = 0;
        let mut data = String_::ToCString_u32(description.op_arrow(), 0, length, &raw mut data_length);
        let _data = rt::guard(&raw mut data);
        if Symbol::is_any_private_name(sym.op_arrow()) {
            return Self::AddOrDisposeString(this, unique_ptr_i8_array::__Cr_release_abd2b(&raw mut data), data_length);
        }
        let str_length: usize = 8usize.wrapping_add(data_length).wrapping_add(1).wrapping_add(1);
        let str_result = NewArray::<i8>(str_length);
        rt::snprintf(str_result, str_length, c"<symbol %s>".as_ptr(), rt::va!(data.get()));
        Self::AddOrDisposeString(this, str_result, str_length.wrapping_sub(1))
    }

    /// Returns a stored string resulting from name, or "<symbol>" for a symbol.
    pub unsafe fn GetName_Tagged_Name(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
    ) -> *const i8 {
        if IsString_Tagged_HeapObject(name.base) {
            let str_ =
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug());
            let length = Self::GetTrimmedLength(this, String_::length(str_.op_arrow()));
            let mut data_length: usize = 0;
            let mut data = String_::ToCString_u32(str_.op_arrow(), 0, length, &raw mut data_length);
            let _data = rt::guard(&raw mut data);
            return Self::AddOrDisposeString(this, unique_ptr_i8_array::__Cr_release_abd2b(&raw mut data), data_length);
        } else if IsSymbol_Tagged_HeapObject(name.base) {
            return Self::GetSymbol(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, Symbol>(name, SourceLocation::CurrentIfDebug()),
            );
        }
        rt::EMPTY.as_ptr()
    }

    /// Returns a stored string resulting from string without truncation.
    pub unsafe fn GetUntruncated(
        this: *mut Self,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> *const i8 {
        let mut data_length: usize = 0;
        let mut data = String_::ToCString(string.op_arrow(), &raw mut data_length);
        let _data = rt::guard(&raw mut data);
        Self::AddOrDisposeString(this, unique_ptr_i8_array::__Cr_release_abd2b(&raw mut data), data_length)
    }

    /// Returns the string representation of the int from the store.
    pub unsafe fn GetName(this: *mut Self, index: i32) -> *const i8 {
        Self::GetFormatted(this, c"%d".as_ptr(), rt::va!(index))
    }

    /// Appends string resulting from name to prefix, then returns the stored
    /// result.
    pub unsafe fn GetConsName(
        this: *mut Self,
        prefix: *const i8,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
    ) -> *const i8 {
        if IsString_Tagged_HeapObject(name.base) {
            let str_ =
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, String_>(name, SourceLocation::CurrentIfDebug());
            let length = Self::GetTrimmedLength(this, String_::length(str_.op_arrow()));
            let mut data_length: usize = 0;
            let mut data = String_::ToCString_u32(str_.op_arrow(), 0, length, &raw mut data_length);
            let _data = rt::guard(&raw mut data);
            let cons_length = data_length.wrapping_add(rt::strlen(prefix)).wrapping_add(1);
            let cons_result = NewArray::<i8>(cons_length);
            rt::snprintf(cons_result, cons_length, c"%s%s".as_ptr(), rt::va!(prefix, data.get()));
            return Self::AddOrDisposeString(this, cons_result, cons_length.wrapping_sub(1));
        } else if IsSymbol_Tagged_HeapObject(name.base) {
            return Self::GetSymbol(
                this,
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, Symbol>(name, SourceLocation::CurrentIfDebug()),
            );
        }
        rt::EMPTY.as_ptr()
    }

    /// Returns true if the string has to be truncated in the store.
    pub unsafe fn NeedsTruncation(this: *const Self, length: u32) -> bool {
        length > Self::GetTrimmedLength(this, length)
    }

    pub unsafe fn GetTrimmedLength(this: *const Self, length: u32) -> u32 {
        if (*this).string_limit_ == 0 {
            return length;
        }
        (*this).string_limit_.min(length)
    }
}

#[inline]
pub unsafe fn ComputeStringHash(str_: *const i8, len: usize) -> u32 {
    let raw_hash_field = RotateLeft32(
        StringHasher::HashSequentialString_i8(
            str_,
            checked_cast_u32_CheckOnFailure_usize(len),
            HashSeed::Default_(),
            std::ptr::null_mut::<__Cr_optional_15d95<bool>>(),
        ),
        2,
    );
    BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>(raw_hash_field)
}

impl StringsStorage {
    /// Reduces the refcount of the given string, freeing it if no other
    /// references are made to it. Returns true if the string was successfully
    /// unref'd, or false if the string was not present in the table.
    pub unsafe fn Release(this: *mut Self, str_: *const i8) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let len: usize = rt::strlen(str_);
        let hash = ComputeStringHash(str_, len);
        let entry = TemplateHashMapImpl_void_ptr_97a1::base_Lookup_void_ptr_ref_u32_const_a0613(
            &raw const (*this).names_.base,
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
            (*this).string_size_ = (*this).string_size_.wrapping_sub(len);
            TemplateHashMapImpl_void_ptr_97a1::base_Remove_void_ptr_ref_u32_72242(
                &raw mut (*this).names_.base,
                &(str_ as *mut rt::c_void),
                hash,
            );
            internal_DeleteArray_T_63_a7703::<i8>(str_);
        }
        true
    }

    /// Returns the number of strings in the store.
    pub unsafe fn GetStringCountForTesting(this: *const Self) -> usize {
        TemplateHashMapImpl_void_ptr_97a1::base_occupancy_const_bf17b(&raw const (*this).names_.base) as usize
    }

    /// Returns the size of strings in the store
    pub unsafe fn GetStringSize(this: *mut Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*this).string_size_
    }

    pub unsafe fn GetEntry(
        this: *mut Self,
        str_: *const i8,
        len: usize,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        let hash = ComputeStringHash(str_, len);
        TemplateHashMapImpl_void_ptr_97a1::base_LookupOrInsert_void_ptr_ref_u32_bde03(
            &raw mut (*this).names_.base,
            &(str_ as *mut rt::c_void),
            hash,
        )
    }
}

/// Provides a storage of strings allocated in C++ heap, to hold them
/// forever, even if they disappear from JS heap or external storage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsStorage {
    pub names_: CustomMatcherTemplateHashMapImpl<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_97a1_Impl>,
    pub mutex_: Mutex,
    pub string_size_: usize,
    pub string_limit_: u32,
}

impl rt::Destroy for StringsStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringsStorage) { StringsStorage::dtor(this) }
}
