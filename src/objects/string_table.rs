// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-table-inl.h, src/objects/string-table.cc, src/objects/string-table.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::stdout;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr_atomic_d8969, __atomic_base_Data_ptr_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_80a71, __Cr_unique_ptr_Data_995ad, make_unique_usize};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::bit_field::{
    BitField_bool_2_1, BitField_u32_2_30, BitField_u32_4_28, base_kMask_d2c8d, base_kMask_faa4e, base_kShift_148a0,
    base_kShift_e82a8,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    PtrComprCageBase, allocation_type, kAcquireLoad, kNotFound, kRelaxedStore, kReleaseStore, kUnsupported,
    string_transition_strategy,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{
    DirectHandle, direct_handle_T_LocalIsolate_ptr_145, indirect_handle_Isolate_ptr,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::{
    Is_ThinString_String_, TryCast_5b58, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_object::{
    HeapObject, IsConsString, IsInternalizedString_Tagged_HeapObject, IsSlicedString_Tagged_HeapObject,
    IsThinString_Tagged_HeapObject,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Brief, op_shl};
use crate::src::objects::off_heap_hash_table::OffHeapHashTableBase_OffHeapStringHashSet;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, ExternalOneByteString, ExternalTwoByteString, InternalizedString, SeqOneByteString, SeqSubStringKey,
    SeqTwoByteString, SequentialStringKey, SharedStringAccessGuardIfNeeded, SlicedString, StringShape, String_,
    String__FlatContent, ThinString,
};
use crate::src::objects::string_forwarding_table::StringForwardingTable;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::visitors::{RootVisitor, root};
use crate::src::snapshot::deserializer::StringTableInsertionKey;
use crate::src::strings::string_hasher::{IsOnly8Bit, StringHasher};
use crate::src::utils::memcopy::{
    CopyChars_u16_u16, CopyChars_u16_u8, CopyChars_u8_u8, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9,
};
use crate::src::utils::ostreams::OFStream;

impl StringTableKey {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn new(raw_hash_field: u32, length: u32) -> Self {
        Self {
            vptr: &raw const StringTableKey_VTABLE.0.0.slots as *const rt::Table,
            raw_hash_field_: raw_hash_field,
            length_: length,
        }
    }

    #[inline]
    pub unsafe fn set_raw_hash_field(this: *mut Self, raw_hash_field: u32) { (*this).raw_hash_field_ = raw_hash_field; }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> u32 {
        BitField_u32_2_30::base_decode_u32_f0a0f::<{ base_kMask_faa4e }, { base_kShift_e82a8 }>((*this).raw_hash_field_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTable_OffHeapStringHashSet {
    pub base: OffHeapHashTableBase_OffHeapStringHashSet,
}

impl StringTable_OffHeapStringHashSet {
    pub const kEntrySize: i32 = 1;

    pub const kMaxEmptyFactor: i32 = 4;

    pub const kMinCapacity: i32 = 2048;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, capacity: i32) {
        OffHeapHashTableBase_OffHeapStringHashSet::ctor(
            this as *mut OffHeapHashTableBase_OffHeapStringHashSet,
            capacity,
        );
    }

    #[inline]
    pub unsafe fn Hash(p1: PtrComprCageBase, key: Tagged_Object) -> u32 {
        Name::hash(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(key, SourceLocation::CurrentIfDebug())
                .op_arrow() as *const Name,
        )
    }

    #[inline]
    pub unsafe fn KeyIsMatch_Isolate_InternalizedStringKey(
        isolate: *mut Isolate,
        key: *mut InternalizedStringKey,
        obj: Tagged_Object,
    ) -> bool {
        let string =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(obj, SourceLocation::CurrentIfDebug());
        if Name::hash(string.op_arrow() as *const Name) != StringTableKey::hash(key as *const StringTableKey) {
            return false;
        }
        if String_::length(string.op_arrow()) != StringTableKey::length(key as *const StringTableKey) {
            return false;
        }
        InternalizedStringKey::IsMatch(key, isolate, string)
    }

    #[inline]
    pub unsafe fn KeyIsMatch_Isolate_SeqOneByteSubStringKey(
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<SeqOneByteString>,
        obj: Tagged_Object,
    ) -> bool {
        let string =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(obj, SourceLocation::CurrentIfDebug());
        if Name::hash(string.op_arrow() as *const Name) != StringTableKey::hash(key as *const StringTableKey) {
            return false;
        }
        if String_::length(string.op_arrow()) != StringTableKey::length(key as *const StringTableKey) {
            return false;
        }
        SeqSubStringKey::<SeqOneByteString>::internal_IsMatch_Isolate_ptr_Tagged_String__d2844(key, isolate, string)
    }

    #[inline]
    pub unsafe fn KeyIsMatch_Isolate_SeqTwoByteSubStringKey(
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<SeqTwoByteString>,
        obj: Tagged_Object,
    ) -> bool {
        let string =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(obj, SourceLocation::CurrentIfDebug());
        if Name::hash(string.op_arrow() as *const Name) != StringTableKey::hash(key as *const StringTableKey) {
            return false;
        }
        if String_::length(string.op_arrow()) != StringTableKey::length(key as *const StringTableKey) {
            return false;
        }
        SeqSubStringKey::<SeqTwoByteString>::internal_IsMatch_Isolate_ptr_Tagged_String__75e2d(key, isolate, string)
    }

    #[inline]
    pub unsafe fn KeyIsMatch_Isolate_OneByteStringKey(
        isolate: *mut Isolate,
        key: *mut SequentialStringKey<u8>,
        obj: Tagged_Object,
    ) -> bool {
        let string =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(obj, SourceLocation::CurrentIfDebug());
        if Name::hash(string.op_arrow() as *const Name) != StringTableKey::hash(key as *const StringTableKey) {
            return false;
        }
        if String_::length(string.op_arrow()) != StringTableKey::length(key as *const StringTableKey) {
            return false;
        }
        SequentialStringKey::<u8>::internal_IsMatch_Isolate_Isolate_ptr_Tagged_String__583_1e65e(key, isolate, string)
    }

    #[inline]
    pub unsafe fn KeyIsMatch_Isolate_TwoByteStringKey(
        isolate: *mut Isolate,
        key: *mut SequentialStringKey<u16>,
        obj: Tagged_Object,
    ) -> bool {
        let string =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(obj, SourceLocation::CurrentIfDebug());
        if Name::hash(string.op_arrow() as *const Name) != StringTableKey::hash(key as *const StringTableKey) {
            return false;
        }
        if String_::length(string.op_arrow()) != StringTableKey::length(key as *const StringTableKey) {
            return false;
        }
        SequentialStringKey::<u16>::internal_IsMatch_Isolate_Isolate_ptr_Tagged_String__583_5bd2c(key, isolate, string)
    }

    #[inline]
    pub unsafe fn KeyIsMatch_Isolate_StringTableInsertionKey(
        isolate: *mut Isolate,
        key: *mut StringTableInsertionKey,
        obj: Tagged_Object,
    ) -> bool {
        let string =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(obj, SourceLocation::CurrentIfDebug());
        if Name::hash(string.op_arrow() as *const Name) != StringTableKey::hash(key as *const StringTableKey) {
            return false;
        }
        if String_::length(string.op_arrow()) != StringTableKey::length(key as *const StringTableKey) {
            return false;
        }
        StringTableInsertionKey::IsMatch_Isolate(key, isolate, string)
    }

    #[inline]
    pub unsafe fn KeyIsMatch_LocalIsolate_OneByteStringKey(
        isolate: *mut LocalIsolate,
        key: *mut SequentialStringKey<u8>,
        obj: Tagged_Object,
    ) -> bool {
        let string =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(obj, SourceLocation::CurrentIfDebug());
        if Name::hash(string.op_arrow() as *const Name) != StringTableKey::hash(key as *const StringTableKey) {
            return false;
        }
        if String_::length(string.op_arrow()) != StringTableKey::length(key as *const StringTableKey) {
            return false;
        }
        SequentialStringKey::<u8>::internal_IsMatch_LocalIsolate_LocalIsolate_ptr_Tagged_String__583_9966f(
            key, isolate, string,
        )
    }

    #[inline]
    pub unsafe fn KeyIsMatch_LocalIsolate_TwoByteStringKey(
        isolate: *mut LocalIsolate,
        key: *mut SequentialStringKey<u16>,
        obj: Tagged_Object,
    ) -> bool {
        let string =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(obj, SourceLocation::CurrentIfDebug());
        if Name::hash(string.op_arrow() as *const Name) != StringTableKey::hash(key as *const StringTableKey) {
            return false;
        }
        if String_::length(string.op_arrow()) != StringTableKey::length(key as *const StringTableKey) {
            return false;
        }
        SequentialStringKey::<u16>::internal_IsMatch_LocalIsolate_LocalIsolate_ptr_Tagged_String__583_d45fb(
            key, isolate, string,
        )
    }

    #[inline]
    pub unsafe fn KeyIsMatch_LocalIsolate_3220(
        isolate: *mut LocalIsolate,
        key: *mut StringTableInsertionKey,
        obj: Tagged_Object,
    ) -> bool {
        let string =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(obj, SourceLocation::CurrentIfDebug());
        if Name::hash(string.op_arrow() as *const Name) != StringTableKey::hash(key as *const StringTableKey) {
            return false;
        }
        if String_::length(string.op_arrow()) != StringTableKey::length(key as *const StringTableKey) {
            return false;
        }
        StringTableInsertionKey::IsMatch_LocalIsolate(key, isolate, string)
    }

    #[inline]
    pub unsafe fn GetKey(this: *const Self, cage_base: PtrComprCageBase, index: InternalIndex) -> Tagged_Object {
        OffHeapHashTableBase_OffHeapStringHashSet::slot(
            this as *const OffHeapHashTableBase_OffHeapStringHashSet,
            index,
            0,
        )
        .base
        .Acquire_Load_PtrComprCageBase(cage_base)
    }

    #[inline]
    pub unsafe fn SetKey(this: *mut Self, index: InternalIndex, key: Tagged_Object) {
        OffHeapHashTableBase_OffHeapStringHashSet::slot(
            this as *const OffHeapHashTableBase_OffHeapStringHashSet,
            index,
            0,
        )
        .base
        .Release_Store(key);
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, index: InternalIndex, key: internal_Tagged_c3d49<String_, Tagged_HeapObject>) {
        Self::SetKey(this, index, Tagged_Object::new_TaggedImpl_1_usize(key.base.base));
    }
}

/// Data holds the actual data of the string table, including capacity and number
/// of elements.
///
/// It is a variable sized structure, with a "header" followed directly in memory
/// by the elements themselves. These are accessed as offsets from the elements_
/// field, which itself provides storage for the first element.
///
/// The elements themselves are stored as an open-addressed hash table, with
/// quadratic probing and Smi 0 and Smi 1 as the empty and deleted sentinels,
/// respectively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTable_Data {
    pub previous_data_: __Cr_unique_ptr_Data_995ad,
    pub table_: StringTable_OffHeapStringHashSet,
}

impl StringTable_Data {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_Data_995ad::__Cr_dtor_b8379(&raw mut (*this).previous_data_);
    }

    #[inline]
    pub unsafe fn table(this: *mut Self) -> *mut StringTable_OffHeapStringHashSet { &raw mut (*this).table_ }

    #[inline]
    pub unsafe fn IterateElements(this: *mut Self, visitor: *mut RootVisitor) {
        OffHeapHashTableBase_OffHeapStringHashSet::IterateElements(
            &raw mut (*this).table_.base,
            root::kStringTable,
            visitor,
        );
    }

    #[inline]
    pub unsafe fn IterateElementsRange(this: *mut Self, visitor: *mut RootVisitor, start: i32, end: i32) {
        OffHeapHashTableBase_OffHeapStringHashSet::IterateElementsRange(
            &raw mut (*this).table_.base,
            root::kStringTable,
            visitor,
            start,
            end,
        );
    }

    #[inline]
    pub unsafe fn DropPreviousData(this: *mut Self) {
        __Cr_unique_ptr_Data_995ad::__Cr_reset_Data_ptr_e62c9(
            &raw mut (*this).previous_data_,
            std::ptr::null_mut::<Self>(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, capacity: i32) {
        (*this).previous_data_ = __Cr_unique_ptr_Data_995ad::new_157();
        StringTable_OffHeapStringHashSet::ctor(&raw mut (*this).table_, capacity);
    }

    pub unsafe fn op_new(size: usize, capacity: i32) -> *mut rt::c_void {
        // Make sure the size given is the size of the Data structure.
        OffHeapHashTableBase_OffHeapStringHashSet::Allocate_Data_20(capacity)
    }

    pub unsafe fn op_delete(table: *mut rt::c_void) { OffHeapHashTableBase_OffHeapStringHashSet::Free(table); }

    pub unsafe fn GetCurrentMemoryUsage(this: *const Self) -> usize {
        let mut usage: usize = size_of::<Self>().wrapping_add((*this).table_.base.GetSizeExcludingHeader_const());
        if (*this).previous_data_.to_bool() {
            usage = usage.wrapping_add(Self::GetCurrentMemoryUsage((*this).previous_data_.op_arrow()));
        }
        usage
    }

    pub unsafe fn New(capacity: i32) -> __Cr_unique_ptr_Data_995ad {
        let p_1 = Self::op_new(size_of::<Self>(), capacity) as *mut Self;
        Self::ctor(p_1, capacity);
        __Cr_unique_ptr_Data_995ad::new_165(p_1)
    }

    pub unsafe fn Resize(
        cage_base: PtrComprCageBase,
        mut data: __Cr_unique_ptr_Data_995ad,
        capacity: i32,
    ) -> __Cr_unique_ptr_Data_995ad {
        let _data = rt::guard(&raw mut data);
        let p_1 = Self::op_new(size_of::<Self>(), capacity) as *mut Self;
        Self::ctor(p_1, capacity);
        let mut new_data = __Cr_unique_ptr_Data_995ad::new_165(p_1);
        let _new_data = rt::guard(&raw mut new_data);
        OffHeapHashTableBase_OffHeapStringHashSet::RehashInto(
            &raw mut (*data.op_arrow()).table_.base,
            cage_base,
            &raw mut (*new_data.op_arrow()).table_,
        );
        __Cr_unique_ptr_Data_995ad::__Cr_op_assign_unique_ptr_Data_ref_233a7(
            &raw mut (*new_data.op_arrow()).previous_data_,
            &raw mut data,
        );
        core::mem::forget(_new_data);
        new_data
    }

    pub unsafe fn Print(this: *const Self, cage_base: PtrComprCageBase) {
        rt::local!(os, OFStream);
        OFStream::ctor(os, *stdout.p());
        let _os = rt::guard(os);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"StringTable {".as_ptr()),
            Some(endl_i8_char_traits_i8),
        );
        let mut range_1 = InternalIndex_Range::new((*this).table_.base.capacity() as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            ostream::__Cr_op_shl_fn_54236(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"  ".as_ptr()),
                            i.as_uint32(),
                        ),
                        c": ".as_ptr(),
                    ),
                    &Brief::new::<1>(
                        StringTable_OffHeapStringHashSet::GetKey(&raw const (*this).table_, cage_base, i).base,
                    ),
                ),
                Some(endl_i8_char_traits_i8),
            );
            InternalIndex::op_inc(&raw mut begin_1);
        }
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"}".as_ptr()),
            Some(endl_i8_char_traits_i8),
        );
    }
}

impl StringTable {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).data_ = {
            __Cr_atomic_d8969::<*mut StringTable_Data>::new_T(__Cr_unique_ptr_Data_995ad::release(
                &mut rt::scoped(StringTable_Data::New(StringTable_OffHeapStringHashSet::kMinCapacity)).0,
            ))
        };
        Mutex::ctor(&raw mut (*this).write_mutex_);
        (*this).isolate_ = isolate;
    }

    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = __atomic_base_Data_ptr_0::to_Data_ptr(&raw const (*this).data_.base);
        if !p_1.is_null() {
            StringTable_Data::dtor(p_1);
            StringTable_Data::op_delete(p_1 as *mut rt::c_void);
        }
        Mutex::dtor(&raw mut (*this).write_mutex_);
    }

    pub unsafe fn Capacity(this: *const Self) -> i32 {
        (*StringTable_Data::table(__atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_acquire,
        )))
        .base
        .capacity()
    }

    pub unsafe fn NumberOfElements(this: *const Self) -> i32 {
        let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).write_mutex_));
        (*StringTable_Data::table(__atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_relaxed,
        )))
        .base
        .number_of_elements()
    }
}

/// InternalizedStringKey carries a string/internalized-string object as key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringKey {
    pub base: StringTableKey,
    pub string_: DirectHandle<String_>,
    /// Copy of the string to be internalized (only set if the string is not
    /// in-place internalizable). We can't override the original string, as
    /// internalized external strings don't set the resource directly (deferred to
    /// MakeThin to ensure unique ownership of the resource), and thus would break
    /// equality checks in case of hash collisions.
    pub internalized_string_: MaybeDirectHandle<InternalizedString>,
    pub maybe_internalized_map_: MaybeDirectHandle<Map>,
    pub encoding_: InternalizedStringKey_Encoding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringKey_vtable {
    pub destroy: unsafe fn(*mut InternalizedStringKey),
    pub delete: unsafe fn(*mut InternalizedStringKey),
    pub IsThinString: unsafe fn(*mut InternalizedStringKey) -> bool,
    pub UnwrapThinString:
        unsafe fn(*mut InternalizedStringKey) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
}

pub static InternalizedStringKey_VTABLE: rt::Const<(rt::VTable<InternalizedStringKey_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InternalizedStringKey_vtable {
            destroy: InternalizedStringKey::dtor,
            delete: |p0| unsafe {
                InternalizedStringKey::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsThinString: InternalizedStringKey::IsThinString,
            UnwrapThinString: InternalizedStringKey::UnwrapThinString,
        },
    },));

impl InternalizedStringKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringTableKey::dtor(this as *mut StringTableKey); }
}

pub type InternalizedStringKey_Encoding = i32;
pub mod internalized_string_key_encoding {
    pub const kUnknown: i32 = 0;
    pub const kOneByte: i32 = 1;
    pub const kTwoByte: i32 = 2;
}

impl InternalizedStringKey {
    /// `encoding` is set to `kOneByte` or `kTwoByte` by callers that just hashed
    /// `string` and observed via the hasher whether the content fits in one byte.
    /// If `encoding` is `kUnknown` (e.g., `string` was already hashed prior to
    /// LookupString), PrepareForInsertion will inspect the string on a table miss
    /// to ensure strings with one-byte content are always internalized as
    /// one-byte.
    #[inline]
    pub unsafe fn new(string: DirectHandle<String_>, hash: u32, encoding: InternalizedStringKey_Encoding) -> Self {
        let mut this = Self {
            base: StringTableKey::new(
                hash,
                String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            ),
            string_: string,
            internalized_string_: MaybeDirectHandle::<InternalizedString>::new(),
            maybe_internalized_map_: MaybeDirectHandle::<Map>::new(),
            encoding_: encoding,
        };
        this.base.vptr = &raw const InternalizedStringKey_VTABLE.0.0.slots as *const rt::Table;
        // When sharing the string table, it's possible that another thread already
        // internalized the key, in which case StringTable::LookupKey will perform a
        // redundant lookup and return the already internalized copy.
        this
    }

    #[inline]
    pub unsafe fn IsMatch(
        this: *mut Self,
        isolate: *mut Isolate,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        String_::SlowEqualsNonThinSameLength(
            (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            StringTableKey::length(this as *const StringTableKey),
            string,
        )
    }

    #[inline]
    pub unsafe fn PrepareForInsertion(this: *mut Self, isolate: *mut Isolate) {
        let known_one_byte_content = Self::IsOneByte(this, isolate);
        let strategy = Factory::ComputeInternalizationStrategyForString(
            Isolate::factory(isolate),
            (*this).string_,
            &raw mut (*this).maybe_internalized_map_,
            known_one_byte_content,
        );
        match strategy {
            string_transition_strategy::kCopy => {}
            string_transition_strategy::kInPlace => {
                // In-place transition will be done in GetHandleForInsertion, when we
                // are sure that we are going to insert the string into the table.
                return;
            }
            string_transition_strategy::kAlreadyTransitioned => {
                // We can see already internalized strings here only when sharing the
                // string table and allowing concurrent internalization.
                (*this).internalized_string_ = MaybeDirectHandle::<InternalizedString>::new_T_259::<InternalizedString>(
                    internal_Cast_T_SourceLocation_520_cef79::<String_, InternalizedString>(
                        (*this).string_,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                return;
            }
            _ => {}
        }
        // Copying the string here is always threadsafe, as no instance type
        // requiring a copy can transition any further.
        let shape = StringShape::new_Tagged_String_((*this).string_.internal_op_deref_const_6bcd5());
        // External strings get special treatment, to avoid copying their
        // contents as long as they are not uncached, the string table is not
        // shared, and we are not executing an API interrupt (where MakeThin is
        // skipped).
        // If the string table is shared, another thread could lookup a string with
        // the same content before this thread completes MakeThin (which sets the
        // resource), resulting in a string table hit returning the string we just
        // created that is not correctly initialized.
        let can_move_resource = !FlagValues::shared_string_table.to_bool()
            && !shape.IsUncachedExternal()
            && !Isolate::is_executing_api_interrupt(isolate);
        if can_move_resource && shape.IsExternalOneByte() {
            // Shared external strings are always in-place internalizable.
            // If this assumption is invalidated in the future, make sure that we
            // fully initialize (copy contents) for shared external strings, as the
            // original string is not transitioned to a ThinString (setting the
            // resource) immediately.
            (*this).internalized_string_ = MaybeDirectHandle::<InternalizedString>::new_T_259::<InternalizedString>(
                Factory::InternalizeExternalString::<ExternalOneByteString>(Isolate::factory(isolate), (*this).string_),
            );
        } else if can_move_resource && shape.IsExternalTwoByte() && !known_one_byte_content {
            // Shared external strings are always in-place internalizable.
            // If this assumption is invalidated in the future, make sure that we
            // fully initialize (copy contents) for shared external strings, as the
            // original string is not transitioned to a ThinString (setting the
            // resource) immediately.
            // External two-byte strings whose content fits in one byte fall through
            // to NewInternalizedStringImpl below, which allocates a SeqOneByteString.
            // The original external resource stays alive on the source string until
            // it is migrated by MakeThin.
            (*this).internalized_string_ = MaybeDirectHandle::<InternalizedString>::new_T_259::<InternalizedString>(
                Factory::InternalizeExternalString::<ExternalTwoByteString>(Isolate::factory(isolate), (*this).string_),
            );
        } else {
            // Otherwise allocate a new internalized string.
            (*this).internalized_string_ = MaybeDirectHandle::<InternalizedString>::new_T_259::<InternalizedString>(
                Factory::NewInternalizedStringImpl(
                    Isolate::factory(isolate),
                    (*this).string_,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                    known_one_byte_content,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn GetHandleForInsertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<InternalizedString> {
        let mut internalized_map = DirectHandle::<Map>::new();
        // When preparing the string, the strategy was to in-place migrate it.
        if (*this).maybe_internalized_map_.internal_ToHandle_T_const_282_87837(&raw mut internalized_map) {
            // It is always safe to overwrite the map. The only transition possible
            // is another thread migrated the string to internalized already.
            // Migrations to thin are impossible, as we only call this method on table
            // misses inside the critical section.
            HeapObject::set_map_safe_transition_no_write_barrier(
                (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                isolate,
                internalized_map.internal_op_deref_const_6bcd5(),
                kRelaxedStore,
            );
            return internal_Cast_T_SourceLocation_520_cef79::<String_, InternalizedString>(
                (*this).string_,
                SourceLocation::CurrentIfDebug(),
            );
        }
        // We prepared an internalized copy for the string or the string was already
        // internalized.
        // In theory we could have created a copy of a SeqString in young generation
        // that has been promoted to old space by now. In that case we could
        // in-place migrate the original string instead of internalizing the copy
        // and migrating the original string to a ThinString. This scenario doesn't
        // seem to be common enough to justify re-computing the strategy here.
        (*this).internalized_string_.ToHandleChecked()
    }

    #[inline]
    pub unsafe fn IsThinString(this: *mut Self) -> bool {
        Is_ThinString_String_((*this).string_.internal_op_deref_const_6bcd5())
    }

    #[inline]
    pub unsafe fn UnwrapThinString(this: *mut Self) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject> {
        ThinString::actual(
            internal_Cast_T_SourceLocation_520_d1ea1::<String_, ThinString>(
                (*this).string_.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    }

    #[inline]
    pub unsafe fn IsOneByte(this: *mut Self, isolate: *mut Isolate) -> bool {
        match (*this).encoding_ {
            internalized_string_key_encoding::kOneByte => return true,
            internalized_string_key_encoding::kTwoByte => return false,
            internalized_string_key_encoding::kUnknown => {
                if String_::IsOneByteRepresentation(
                    (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) || Name::IsIntegerIndex(StringTableKey::raw_hash_field(this as *const StringTableKey))
                {
                    (*this).encoding_ = internalized_string_key_encoding::kOneByte;
                    return true;
                }
                let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
                let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate);
                let _access_guard = rt::guard(&raw mut access_guard);
                let mut flat = rt::room!(String__FlatContent);
                String_::GetFlatContent_SharedStringAccessGuardIfNeeded_ref(
                    &raw mut flat,
                    (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                let is_one_byte = String__FlatContent::IsOneByte(&raw const flat)
                    || IsOnly8Bit(
                        String__FlatContent::ToUC16Vector(&raw const flat).begin(),
                        StringTableKey::length(this as *const StringTableKey),
                    );
                (*this).encoding_ = if is_one_byte {
                    internalized_string_key_encoding::kOneByte
                } else {
                    internalized_string_key_encoding::kTwoByte
                };
                return is_one_byte;
            }
            _ => {}
        }
        rt::unreachable()
    }
}

pub unsafe fn SetInternalizedReference(
    isolate: *mut Isolate,
    string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    internalized: internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
) {
    if String_::IsShared(string.op_arrow()) || FlagValues::always_use_string_forwarding_table.to_bool() {
        if !FlagValues::shared_string_table.to_bool() {
            // Shared Strings without a shared string table can't transition
            // to a ThinString. We do nothing here.
            return;
        }
        let mut field = Name::raw_hash_field_AcquireLoadTag(string.op_arrow() as *const Name, kAcquireLoad);
        // Don't use the forwarding table for strings that have an integer index.
        // Using the hash field for the integer index is more beneficial than
        // using it to store the forwarding index to the internalized string.
        if Name::IsIntegerIndex(field) {
            return;
        }
        // Check one last time if we already have an internalized forwarding index
        // to prevent too many copies of the string in the forwarding table.
        if Name::IsInternalizedForwardingIndex(field) {
            return;
        }
        // If we already have an entry for an external resource in the table, update
        // the entry instead of creating a new one. There is no guarantee that we
        // will always update existing records instead of creating new ones, but
        // races should be rare.
        if Name::IsForwardingIndex(field) {
            let forwarding_index =
                BitField_u32_4_28::base_decode_u32_f0a0f::<{ base_kMask_d2c8d }, { base_kShift_148a0 }>(field) as i32;
            StringForwardingTable::UpdateForwardString(
                Isolate::string_forwarding_table(isolate),
                forwarding_index,
                internalized,
            );
            // Update the forwarding index type to include internalized.
            field = BitField_bool_2_1::update_u32_bool::<{ BitField_bool_2_1::base_kMask_79836 }, { base_kShift_e82a8 }>(
                field, true,
            );
            Name::set_raw_hash_field_ReleaseStoreTag(string.op_arrow() as *mut Name, field, kReleaseStore);
        } else {
            let forwarding_index = StringForwardingTable::AddForwardString(
                Isolate::string_forwarding_table(isolate),
                string,
                internalized,
            );
            Name::set_raw_hash_field_ReleaseStoreTag(
                string.op_arrow() as *mut Name,
                Name::CreateInternalizedForwardingIndex(forwarding_index as u32),
                kReleaseStore,
            );
        }
    } else if !Isolate::is_executing_api_interrupt(isolate) {
        // Skip transitioning strings to ThinStrings during API interrupts. MakeThin
        // shrinks SeqStrings in-place and releases ExternalString resources, which
        // would invalidate cached StringPrepareForGetCodeUnit pointers in compiled
        // Wasm loops.
        String_::MakeThin_Isolate(string.op_arrow(), isolate, internalized);
    }
}

impl StringTable {
    /// Find string in the string table. If it is not there yet, it is
    /// added. The return value is the string found.
    pub unsafe fn LookupString(
        this: *mut Self,
        isolate: *mut Isolate,
        string: DirectHandle<String_>,
    ) -> DirectHandle<InternalizedString> {
        // When sharing the string table, internalization is allowed to be concurrent
        // from multiple Isolates, assuming that:
        //
        //  - All in-place internalizable strings (i.e. old-generation flat strings)
        //    and internalized strings are in the shared heap.
        //  - LookupKey supports concurrent access (see comment below).
        //
        // These assumptions guarantee the following properties:
        //
        //  - String::Flatten is not threadsafe but is only called on non-shared
        //    strings, since non-flat strings are not shared.
        //
        //  - String::ComputeAndSetRawHash is threadsafe on flat strings. This is safe
        //    because the characters are immutable and the same hash will be
        //    computed. The hash field is set with relaxed memory order. A thread that
        //    doesn't see the hash may do redundant work but will not be incorrect.
        //
        //  - In-place internalizable strings do not incur a copy regardless of string
        //    table sharing. The map mutation is threadsafe even with relaxed memory
        //    order, because for concurrent table lookups, the "losing" thread will be
        //    correctly ordered by LookupKey's write mutex and see the updated map
        //    during the re-lookup.
        //
        // For lookup misses, the internalized string map is the same map in RO space
        // regardless of which thread is doing the lookup.
        //
        // For lookup hits, we use the StringForwardingTable for shared strings to
        // delay the transition into a ThinString to the next stop-the-world GC.
        let mut result = DirectHandle::<InternalizedString>::new();
        let flat_string = DirectHandle::<String_>::internal_new_T_674_f08ef(String_::Flatten_String__Handle(
            isolate,
            indirect_handle_Isolate_ptr::<String_>(string, isolate),
            allocation_type::kYoung,
        ));
        if !TryCast_5b58(flat_string, &raw mut result) {
            let mut raw_hash_field = Name::raw_hash_field_AcquireLoadTag(
                flat_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name,
                kAcquireLoad,
            );
            if Name::IsInternalizedForwardingIndex(raw_hash_field) {
                let index = BitField_u32_4_28::base_decode_u32_f0a0f::<{ base_kMask_d2c8d }, { base_kShift_148a0 }>(
                    raw_hash_field,
                ) as i32;
                result = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    StringForwardingTable::GetForwardString(
                        Isolate::string_forwarding_table(isolate),
                        PtrComprCageBase::new_Isolate_ptr(isolate),
                        index,
                    ),
                    isolate,
                );
            } else {
                // Capture whether the hasher's IsOnly8Bit pass observed all-one-byte
                // content, so the table key can ask for a canonicalized one-byte
                // internalized copy without a second scan. If the hash was already
                // computed or EnsureRawHash did not scan the content, the encoding stays
                // kUnknown and PrepareForInsertion will inspect the string on a miss.
                let mut encoding = internalized_string_key_encoding::kUnknown;
                if !Name::IsHashFieldComputed(raw_hash_field) {
                    let mut one_byte_content = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
                    raw_hash_field = Name::EnsureRawHash_optional_bool_ptr(
                        flat_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name,
                        &raw mut one_byte_content,
                    );
                    if one_byte_content.base.base.base.base.base.__Cr_has_value_const_bef97() {
                        encoding = if *__Cr_optional_15d95::<bool>::__Cr_op_deref_67575(&raw mut one_byte_content) {
                            internalized_string_key_encoding::kOneByte
                        } else {
                            internalized_string_key_encoding::kTwoByte
                        };
                    }
                }
                let mut key = InternalizedStringKey::new(flat_string, raw_hash_field, encoding);
                result = Self::LookupKey_InternalizedStringKey_Isolate(this, isolate, &raw mut key);
            }
        }
        if string.internal_op_deref_const_6bcd5().base.base.op_ne::<1>(result.internal_op_deref_const_6bcd5().base.base)
            && !IsThinString_Tagged_HeapObject(string.internal_op_deref_const_6bcd5().base)
        {
            SetInternalizedReference(
                isolate,
                string.internal_op_deref_const_6bcd5(),
                result.internal_op_deref_const_6bcd5(),
            );
        }
        result
    }

    /// Returns true if the string is already in the string table.
    pub unsafe fn HasString(this: *mut Self, isolate: *mut Isolate, string: DirectHandle<String_>) -> bool {
        let mut result = DirectHandle::<InternalizedString>::new();
        let flat_string = DirectHandle::<String_>::internal_new_T_674_f08ef(String_::Flatten_String__Handle(
            isolate,
            indirect_handle_Isolate_ptr::<String_>(string, isolate),
            allocation_type::kYoung,
        ));
        if TryCast_5b58(flat_string, &raw mut result) {
            return true;
        }
        let mut raw_hash_field = Name::raw_hash_field_AcquireLoadTag(
            flat_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name,
            kAcquireLoad,
        );
        if Name::IsInternalizedForwardingIndex(raw_hash_field) {
            return true;
        }
        if !Name::IsHashFieldComputed(raw_hash_field) {
            raw_hash_field =
                Name::EnsureRawHash(flat_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name);
        }
        let mut key =
            InternalizedStringKey::new(flat_string, raw_hash_field, internalized_string_key_encoding::kUnknown);
        Self::TryLookupKey_InternalizedStringKey_Isolate(this, isolate, &raw mut key)
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97()
    }

    /// Try to find a string in the string table using the given key, without
    /// inserting it if not found. This is a lock-free, read-only probe.
    pub unsafe fn TryLookupKey_InternalizedStringKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut InternalizedStringKey,
    ) -> __Cr_optional_15d95<DirectHandle<InternalizedString>> {
        // See LookupKey for the concurrency safety argument.
        let current_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_acquire,
        );
        let current_table = StringTable_Data::table(current_data);
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_Isolate_ba48(
            current_table as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            key,
            StringTableKey::hash(key as *const StringTableKey),
        );
        if entry.is_not_found() {
            return __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_T_389_124fd(
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                    StringTable_OffHeapStringHashSet::GetKey(
                        current_table,
                        PtrComprCageBase::new_Isolate_ptr(isolate),
                        entry,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        )
    }

    pub unsafe fn TryLookupKey_SeqOneByteSubStringKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<SeqOneByteString>,
    ) -> __Cr_optional_15d95<DirectHandle<InternalizedString>> {
        // See LookupKey for the concurrency safety argument.
        let current_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_acquire,
        );
        let current_table = StringTable_Data::table(current_data);
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_Isolate_38ec(
            current_table as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            key,
            StringTableKey::hash(key as *const StringTableKey),
        );
        if entry.is_not_found() {
            return __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_T_389_124fd(
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                    StringTable_OffHeapStringHashSet::GetKey(
                        current_table,
                        PtrComprCageBase::new_Isolate_ptr(isolate),
                        entry,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        )
    }

    pub unsafe fn TryLookupKey_SeqTwoByteSubStringKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<SeqTwoByteString>,
    ) -> __Cr_optional_15d95<DirectHandle<InternalizedString>> {
        // See LookupKey for the concurrency safety argument.
        let current_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_acquire,
        );
        let current_table = StringTable_Data::table(current_data);
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_Isolate_9e53(
            current_table as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            key,
            StringTableKey::hash(key as *const StringTableKey),
        );
        if entry.is_not_found() {
            return __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_T_389_124fd(
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                    StringTable_OffHeapStringHashSet::GetKey(
                        current_table,
                        PtrComprCageBase::new_Isolate_ptr(isolate),
                        entry,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        )
    }

    pub unsafe fn TryLookupKey_OneByteStringKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut SequentialStringKey<u8>,
    ) -> __Cr_optional_15d95<DirectHandle<InternalizedString>> {
        // See LookupKey for the concurrency safety argument.
        let current_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_acquire,
        );
        let current_table = StringTable_Data::table(current_data);
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_Isolate_OneByteStringKey_ptr(
            current_table as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            key,
            StringTableKey::hash(key as *const StringTableKey),
        );
        if entry.is_not_found() {
            return __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_T_389_124fd(
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                    StringTable_OffHeapStringHashSet::GetKey(
                        current_table,
                        PtrComprCageBase::new_Isolate_ptr(isolate),
                        entry,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        )
    }

    pub unsafe fn TryLookupKey_OneByteStringKey_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        key: *mut SequentialStringKey<u8>,
    ) -> __Cr_optional_15d95<DirectHandle<InternalizedString>> {
        // See LookupKey for the concurrency safety argument.
        let current_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_acquire,
        );
        let current_table = StringTable_Data::table(current_data);
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_LocalIsolate_eeef(
            current_table as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            key,
            StringTableKey::hash(key as *const StringTableKey),
        );
        if entry.is_not_found() {
            return __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_T_389_124fd(
            direct_handle_T_LocalIsolate_ptr_145::<InternalizedString>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                    StringTable_OffHeapStringHashSet::GetKey(
                        current_table,
                        PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                        entry,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        )
    }

    pub unsafe fn TryLookupKey_TwoByteStringKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut SequentialStringKey<u16>,
    ) -> __Cr_optional_15d95<DirectHandle<InternalizedString>> {
        // See LookupKey for the concurrency safety argument.
        let current_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_acquire,
        );
        let current_table = StringTable_Data::table(current_data);
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_Isolate_TwoByteStringKey_ptr(
            current_table as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            key,
            StringTableKey::hash(key as *const StringTableKey),
        );
        if entry.is_not_found() {
            return __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_T_389_124fd(
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                    StringTable_OffHeapStringHashSet::GetKey(
                        current_table,
                        PtrComprCageBase::new_Isolate_ptr(isolate),
                        entry,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        )
    }

    pub unsafe fn TryLookupKey_TwoByteStringKey_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        key: *mut SequentialStringKey<u16>,
    ) -> __Cr_optional_15d95<DirectHandle<InternalizedString>> {
        // See LookupKey for the concurrency safety argument.
        let current_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_acquire,
        );
        let current_table = StringTable_Data::table(current_data);
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_LocalIsolate_692c(
            current_table as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            key,
            StringTableKey::hash(key as *const StringTableKey),
        );
        if entry.is_not_found() {
            return __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_T_389_124fd(
            direct_handle_T_LocalIsolate_ptr_145::<InternalizedString>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                    StringTable_OffHeapStringHashSet::GetKey(
                        current_table,
                        PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                        entry,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        )
    }

    pub unsafe fn TryLookupKey_StringTableInsertionKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut StringTableInsertionKey,
    ) -> __Cr_optional_15d95<DirectHandle<InternalizedString>> {
        // See LookupKey for the concurrency safety argument.
        let current_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_acquire,
        );
        let current_table = StringTable_Data::table(current_data);
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_Isolate_f5a5(
            current_table as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            key,
            StringTableKey::hash(key as *const StringTableKey),
        );
        if entry.is_not_found() {
            return __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_T_389_124fd(
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                    StringTable_OffHeapStringHashSet::GetKey(
                        current_table,
                        PtrComprCageBase::new_Isolate_ptr(isolate),
                        entry,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        )
    }

    pub unsafe fn TryLookupKey_320b(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        key: *mut StringTableInsertionKey,
    ) -> __Cr_optional_15d95<DirectHandle<InternalizedString>> {
        // See LookupKey for the concurrency safety argument.
        let current_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_acquire,
        );
        let current_table = StringTable_Data::table(current_data);
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_LocalIsolate_378a(
            current_table as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            key,
            StringTableKey::hash(key as *const StringTableKey),
        );
        if entry.is_not_found() {
            return __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_new_T_389_124fd(
            direct_handle_T_LocalIsolate_ptr_145::<InternalizedString>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                    StringTable_OffHeapStringHashSet::GetKey(
                        current_table,
                        PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                        entry,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
        )
    }

    /// Find string in the string table, using the given key. If the string is not
    /// there yet, it is created (by the key) and added. The return value is the
    /// string found.
    pub unsafe fn LookupKey_InternalizedStringKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut InternalizedStringKey,
    ) -> DirectHandle<InternalizedString> {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let mut result = Self::TryLookupKey_InternalizedStringKey_Isolate(this, isolate, key);
        if result.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(&raw mut result);
        }
        // No entry found, so adding new string.
        InternalizedStringKey::PrepareForInsertion(key, isolate);
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_Isolate_ptr(isolate), 1);
            let table = StringTable_Data::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if InternalizedStringKey::IsThinString(key) {
                return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    InternalizedStringKey::UnwrapThinString(key),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntryOrInsertionEntry_Isolate_9fcb(
                table as *const OffHeapHashTableBase_OffHeapStringHashSet,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element =
                StringTable_OffHeapStringHashSet::GetKey(table, PtrComprCageBase::new_Isolate_ptr(isolate), entry);
            if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = InternalizedStringKey::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = InternalizedStringKey::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::OverwriteDeletedAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                        element,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn LookupKey_SeqOneByteSubStringKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<SeqOneByteString>,
    ) -> DirectHandle<InternalizedString> {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let mut result = Self::TryLookupKey_SeqOneByteSubStringKey_Isolate(this, isolate, key);
        if result.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(&raw mut result);
        }
        // No entry found, so adding new string.
        SeqSubStringKey::<SeqOneByteString>::internal_PrepareForInsertion_Isolate_ptr_82508(key, isolate);
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_Isolate_ptr(isolate), 1);
            let table = StringTable_Data::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::IsThinString(key as *mut StringTableKey) {
                return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    StringTableKey::UnwrapThinString(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntryOrInsertionEntry_Isolate_cfeb(
                table as *const OffHeapHashTableBase_OffHeapStringHashSet,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element =
                StringTable_OffHeapStringHashSet::GetKey(table, PtrComprCageBase::new_Isolate_ptr(isolate), entry);
            if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = SeqSubStringKey::<SeqOneByteString>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = SeqSubStringKey::<SeqOneByteString>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::OverwriteDeletedAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                        element,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn LookupKey_SeqTwoByteSubStringKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<SeqTwoByteString>,
    ) -> DirectHandle<InternalizedString> {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let mut result = Self::TryLookupKey_SeqTwoByteSubStringKey_Isolate(this, isolate, key);
        if result.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(&raw mut result);
        }
        // No entry found, so adding new string.
        SeqSubStringKey::<SeqTwoByteString>::internal_PrepareForInsertion_Isolate_ptr_1897b(key, isolate);
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_Isolate_ptr(isolate), 1);
            let table = StringTable_Data::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::IsThinString(key as *mut StringTableKey) {
                return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    StringTableKey::UnwrapThinString(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntryOrInsertionEntry_Isolate_b36f(
                table as *const OffHeapHashTableBase_OffHeapStringHashSet,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element =
                StringTable_OffHeapStringHashSet::GetKey(table, PtrComprCageBase::new_Isolate_ptr(isolate), entry);
            if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = SeqSubStringKey::<SeqTwoByteString>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = SeqSubStringKey::<SeqTwoByteString>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::OverwriteDeletedAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                        element,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn LookupKey_OneByteStringKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut SequentialStringKey<u8>,
    ) -> DirectHandle<InternalizedString> {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let mut result = Self::TryLookupKey_OneByteStringKey_Isolate(this, isolate, key);
        if result.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(&raw mut result);
        }
        // No entry found, so adding new string.
        SequentialStringKey::<u8>::internal_PrepareForInsertion_Isolate_Isolate_ptr_588_320b5(key, isolate);
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_Isolate_ptr(isolate), 1);
            let table = StringTable_Data::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::IsThinString(key as *mut StringTableKey) {
                return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    StringTableKey::UnwrapThinString(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry =
                OffHeapHashTableBase_OffHeapStringHashSet::FindEntryOrInsertionEntry_Isolate_OneByteStringKey_ptr(
                    table as *const OffHeapHashTableBase_OffHeapStringHashSet,
                    isolate,
                    key,
                    StringTableKey::hash(key as *const StringTableKey),
                );
            let element =
                StringTable_OffHeapStringHashSet::GetKey(table, PtrComprCageBase::new_Isolate_ptr(isolate), entry);
            if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = SequentialStringKey::<u8>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = SequentialStringKey::<u8>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::OverwriteDeletedAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                        element,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn LookupKey_OneByteStringKey_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        key: *mut SequentialStringKey<u8>,
    ) -> DirectHandle<InternalizedString> {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let mut result = Self::TryLookupKey_OneByteStringKey_LocalIsolate(this, isolate, key);
        if result.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(&raw mut result);
        }
        // No entry found, so adding new string.
        SequentialStringKey::<u8>::internal_PrepareForInsertion_LocalIsolate_LocalIsolate_ptr_588_97833(key, isolate);
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_LocalIsolate_ptr(isolate), 1);
            let table = StringTable_Data::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::IsThinString(key as *mut StringTableKey) {
                return direct_handle_T_LocalIsolate_ptr_145::<InternalizedString>(
                    StringTableKey::UnwrapThinString(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntryOrInsertionEntry_LocalIsolate_d0bd(
                table as *const OffHeapHashTableBase_OffHeapStringHashSet,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element =
                StringTable_OffHeapStringHashSet::GetKey(table, PtrComprCageBase::new_LocalIsolate_ptr(isolate), entry);
            if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = SequentialStringKey::<u8>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = SequentialStringKey::<u8>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::OverwriteDeletedAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                direct_handle_T_LocalIsolate_ptr_145::<InternalizedString>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                        element,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn LookupKey_TwoByteStringKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut SequentialStringKey<u16>,
    ) -> DirectHandle<InternalizedString> {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let mut result = Self::TryLookupKey_TwoByteStringKey_Isolate(this, isolate, key);
        if result.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(&raw mut result);
        }
        // No entry found, so adding new string.
        SequentialStringKey::<u16>::internal_PrepareForInsertion_Isolate_Isolate_ptr_588_32b56(key, isolate);
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_Isolate_ptr(isolate), 1);
            let table = StringTable_Data::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::IsThinString(key as *mut StringTableKey) {
                return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    StringTableKey::UnwrapThinString(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry =
                OffHeapHashTableBase_OffHeapStringHashSet::FindEntryOrInsertionEntry_Isolate_TwoByteStringKey_ptr(
                    table as *const OffHeapHashTableBase_OffHeapStringHashSet,
                    isolate,
                    key,
                    StringTableKey::hash(key as *const StringTableKey),
                );
            let element =
                StringTable_OffHeapStringHashSet::GetKey(table, PtrComprCageBase::new_Isolate_ptr(isolate), entry);
            if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = SequentialStringKey::<u16>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = SequentialStringKey::<u16>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::OverwriteDeletedAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                        element,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn LookupKey_TwoByteStringKey_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        key: *mut SequentialStringKey<u16>,
    ) -> DirectHandle<InternalizedString> {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let mut result = Self::TryLookupKey_TwoByteStringKey_LocalIsolate(this, isolate, key);
        if result.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(&raw mut result);
        }
        // No entry found, so adding new string.
        SequentialStringKey::<u16>::internal_PrepareForInsertion_LocalIsolate_LocalIsolate_ptr_588_cee26(key, isolate);
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_LocalIsolate_ptr(isolate), 1);
            let table = StringTable_Data::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::IsThinString(key as *mut StringTableKey) {
                return direct_handle_T_LocalIsolate_ptr_145::<InternalizedString>(
                    StringTableKey::UnwrapThinString(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntryOrInsertionEntry_LocalIsolate_662b(
                table as *const OffHeapHashTableBase_OffHeapStringHashSet,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element =
                StringTable_OffHeapStringHashSet::GetKey(table, PtrComprCageBase::new_LocalIsolate_ptr(isolate), entry);
            if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = SequentialStringKey::<u16>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = SequentialStringKey::<u16>::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::OverwriteDeletedAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                direct_handle_T_LocalIsolate_ptr_145::<InternalizedString>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                        element,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn LookupKey_StringTableInsertionKey_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut StringTableInsertionKey,
    ) -> DirectHandle<InternalizedString> {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let mut result = Self::TryLookupKey_StringTableInsertionKey_Isolate(this, isolate, key);
        if result.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(&raw mut result);
        }
        // No entry found, so adding new string.
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_Isolate_ptr(isolate), 1);
            let table = StringTable_Data::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::IsThinString(key as *mut StringTableKey) {
                return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    StringTableKey::UnwrapThinString(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntryOrInsertionEntry_Isolate_ab2a(
                table as *const OffHeapHashTableBase_OffHeapStringHashSet,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element =
                StringTable_OffHeapStringHashSet::GetKey(table, PtrComprCageBase::new_Isolate_ptr(isolate), entry);
            if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = StringTableInsertionKey::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = StringTableInsertionKey::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::OverwriteDeletedAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InternalizedString>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                        element,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn LookupKey_c205(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        key: *mut StringTableInsertionKey,
    ) -> DirectHandle<InternalizedString> {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let mut result = Self::TryLookupKey_320b(this, isolate, key);
        if result.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<DirectHandle<InternalizedString>>::__Cr_value_f7c19(&raw mut result);
        }
        // No entry found, so adding new string.
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_LocalIsolate_ptr(isolate), 1);
            let table = StringTable_Data::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::IsThinString(key as *mut StringTableKey) {
                return direct_handle_T_LocalIsolate_ptr_145::<InternalizedString>(
                    StringTableKey::UnwrapThinString(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntryOrInsertionEntry_LocalIsolate_7d2a(
                table as *const OffHeapHashTableBase_OffHeapStringHashSet,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element =
                StringTable_OffHeapStringHashSet::GetKey(table, PtrComprCageBase::new_LocalIsolate_ptr(isolate), entry);
            if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = StringTableInsertionKey::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else if element.base.op_eq::<1>(OffHeapHashTableBase_OffHeapStringHashSet::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = StringTableInsertionKey::GetHandleForInsertion(key, (*this).isolate_);
                OffHeapHashTableBase_OffHeapStringHashSet::OverwriteDeletedAt_Tagged_InternalizedString(
                    table as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                    new_string.internal_op_deref_const_6bcd5(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                direct_handle_T_LocalIsolate_ptr_145::<InternalizedString>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
                        element,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn EnsureCapacity(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        additional_elements: i32,
    ) -> *mut StringTable_Data {
        // This call is only allowed while the write mutex is held.
        // This load can be relaxed as the table pointer can only be modified while
        // the lock is held.
        let mut data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_relaxed,
        );
        let mut new_capacity: i32 = 0;
        if OffHeapHashTableBase_OffHeapStringHashSet::ShouldResizeToAdd(
            StringTable_Data::table(data) as *mut OffHeapHashTableBase_OffHeapStringHashSet,
            additional_elements,
            &raw mut new_capacity,
        ) {
            let mut new_data =
                StringTable_Data::Resize(cage_base, __Cr_unique_ptr_Data_995ad::new_165(data), new_capacity);
            let _new_data = rt::guard(&raw mut new_data);
            // `new_data` is the new owner of `data`.
            // Release-store the new data pointer as `data_`, so that it can be
            // acquire-loaded by other threads. This string table becomes the owner of
            // the pointer.
            data = __Cr_unique_ptr_Data_995ad::release(&raw mut new_data);
            __atomic_base_Data_ptr_0::store(&raw mut (*this).data_.base, data, memory_order_release);
        }
        data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharBuffer<Char> {
    pub inlined_: [Char; kInlinedBufferSize],
    pub outofline_: __Cr_unique_ptr_80a71<[Char; 0], *mut Char>,
}

impl<Char: Copy> rt::Destroy for CharBuffer<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CharBuffer<Char>) { CharBuffer::<Char>::dtor(this) }
}

impl<Char: Copy> CharBuffer<Char> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).outofline_ = __Cr_unique_ptr_80a71::<[Char; 0], *mut Char>::__Cr_new_435_2f58f();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_80a71::<[Char; 0], *mut Char>::__Cr_dtor_1d923(&raw mut (*this).outofline_);
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self, length: usize) -> __Cr_span_af3c9<Char, *mut Char>
    where
        __Cr_unique_ptr_80a71<[Char; 0], *mut Char>: rt::Destroy,
    {
        if length >= kInlinedBufferSize {
            __Cr_unique_ptr_80a71::<[Char; 0], *mut Char>::__Cr_op_assign_T_2ad63(
                &raw mut (*this).outofline_,
                &mut rt::scoped(make_unique_usize::<Char>(length)).0,
            );
            return __Cr_span_af3c9::<Char, *mut Char>::__Cr_new_T_usize_439_06eeb((*this).outofline_.get(), length);
        }
        __Cr_span_af3c9::<Char, *mut Char>::__Cr_new_T_usize_439_06eeb(&raw mut (*this).inlined_ as *mut Char, length)
    }
}

pub const kInlinedBufferSize: usize = 256;

/// Copies `sink.size()` characters of the direct string `str`, whose shape is
/// `shape`, into `sink`.
#[inline(always)]
pub unsafe fn CopyDirectStringChars_u8(
    sink: __Cr_span_af3c9<u8, *mut u8>,
    str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    shape: StringShape,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    access_guard: *const SharedStringAccessGuardIfNeeded,
) {
    // Even if `sizeof(Char) == 1`, we must check `shape.IsOneByte()` here
    // because in-sandbox corruption can attach a two-byte child to a one-byte
    // ConsString, and calling `GetDirectStringChars<uint8_t>` on a two-byte
    // ExternalString would cause type confusion on the ExternalStringResource.
    if shape.IsOneByte() {
        CopyChars_u8_u8(
            sink.data(),
            String_::GetDirectStringChars_u8_StringShape(str_.op_arrow(), shape, no_gc, access_guard),
            sink.size(),
        );
    } else {
        CopyChars_u16_u8(
            sink.data(),
            String_::GetDirectStringChars_u16_StringShape(str_.op_arrow(), shape, no_gc, access_guard),
            sink.size(),
        );
    }
}

#[inline(always)]
pub unsafe fn CopyDirectStringChars_u16(
    sink: __Cr_span_af3c9<u16, *mut u16>,
    str_: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    shape: StringShape,
    no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    access_guard: *const SharedStringAccessGuardIfNeeded,
) {
    // Even if `sizeof(Char) == 1`, we must check `shape.IsOneByte()` here
    // because in-sandbox corruption can attach a two-byte child to a one-byte
    // ConsString, and calling `GetDirectStringChars<uint8_t>` on a two-byte
    // ExternalString would cause type confusion on the ExternalStringResource.
    if shape.IsOneByte() {
        internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
            sink.data(),
            String_::GetDirectStringChars_u8_StringShape(str_.op_arrow(), shape, no_gc, access_guard),
            sink.size(),
        );
    } else {
        CopyChars_u16_u16(
            sink.data(),
            String_::GetDirectStringChars_u16_StringShape(str_.op_arrow(), shape, no_gc, access_guard),
            sink.size(),
        );
    }
}

#[inline(always)]
pub unsafe fn TryCopyConsStringDirect_u8(
    cons: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    sink: __Cr_span_af3c9<u8, *mut u8>,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    access_guard: *const SharedStringAccessGuardIfNeeded,
) -> bool {
    let first = ConsString::first(cons.op_arrow());
    let second = ConsString::second(cons.op_arrow());
    let first_shape = StringShape::new_Tagged_String_(first);
    let second_shape = StringShape::new_Tagged_String_(second);
    if !first_shape.IsDirect() || !second_shape.IsDirect() {
        return false;
    }
    let first_length = String_::length(first.op_arrow());
    CopyDirectStringChars_u8(
        sink.__Cr_first_usize_const_55157(first_length as usize),
        first,
        first_shape,
        *no_gc,
        access_guard,
    );
    CopyDirectStringChars_u8(
        sink.__Cr_subspan_usize_usize_const_0928d(first_length as usize, dynamic_extent),
        second,
        second_shape,
        *no_gc,
        access_guard,
    );
    true
}

#[inline(always)]
pub unsafe fn TryCopyConsStringDirect_u16(
    cons: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
    sink: __Cr_span_af3c9<u16, *mut u16>,
    no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    access_guard: *const SharedStringAccessGuardIfNeeded,
) -> bool {
    let first = ConsString::first(cons.op_arrow());
    let second = ConsString::second(cons.op_arrow());
    let first_shape = StringShape::new_Tagged_String_(first);
    let second_shape = StringShape::new_Tagged_String_(second);
    if !first_shape.IsDirect() || !second_shape.IsDirect() {
        return false;
    }
    let first_length = String_::length(first.op_arrow());
    CopyDirectStringChars_u16(
        sink.__Cr_first_usize_const_55157(first_length as usize),
        first,
        first_shape,
        *no_gc,
        access_guard,
    );
    CopyDirectStringChars_u16(
        sink.__Cr_subspan_usize_usize_const_0928d(first_length as usize, dynamic_extent),
        second,
        second_shape,
        *no_gc,
        access_guard,
    );
    true
}

impl StringTable_Data {
    /// Helper method for StringTable::TryStringToIndexOrLookupExisting.
    pub unsafe fn TryStringToIndexOrLookupExisting_u8(
        isolate: *mut Isolate,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        source: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        start: usize,
    ) -> usize {
        // TODO(leszeks): This method doesn't really belong on StringTable::Data.
        // Ideally it would be a free function in an anonymous namespace, but that
        // causes issues around method and class visibility.

        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let length = String_::length(string.op_arrow());
        // The source hash is usable if it is not from a sliced string.
        // For sliced strings we need to recalculate the hash from the given offset
        // with the correct length.
        let is_source_hash_usable = start == 0 && length == String_::length(source.op_arrow());
        // First check if the string constains a forwarding index.
        let mut raw_hash_field = Name::raw_hash_field_AcquireLoadTag(source.op_arrow() as *const Name, kAcquireLoad);
        if Name::IsInternalizedForwardingIndex(raw_hash_field) && is_source_hash_usable {
            let index =
                BitField_u32_4_28::base_decode_u32_f0a0f::<{ base_kMask_d2c8d }, { base_kShift_148a0 }>(raw_hash_field)
                    as i32;
            let internalized = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<
                InternalizedString,
            >(StringForwardingTable::GetForwardString(
                Isolate::string_forwarding_table(isolate),
                PtrComprCageBase::new_Isolate_ptr(isolate),
                index,
            ));
            return internalized.base.base.ptr();
        }
        let seed = HashSeed::new_Isolate_ptr(isolate);
        rt::local!(buffer, CharBuffer<u8>);
        CharBuffer::<u8>::ctor(buffer);
        let _buffer = rt::guard(buffer);
        let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate);
        let _access_guard = rt::guard(&raw mut access_guard);
        let chars: *const u8 = if IsConsString(source.base) {
            let dest = CharBuffer::<u8>::Reset(buffer, length as usize);
            if !TryCopyConsStringDirect_u8(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                    source,
                    SourceLocation::CurrentIfDebug(),
                ),
                dest,
                &raw const no_gc,
                &raw const access_guard,
            ) {
                String_::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(
                    source,
                    dest.data(),
                    0,
                    length,
                    &raw const access_guard,
                );
            }
            dest.data()
        } else {
            String_::GetDirectStringChars_u8(source.op_arrow(), &raw const no_gc, &raw const access_guard).add(start)
        };
        if !Name::IsHashFieldComputed(raw_hash_field) || !is_source_hash_usable {
            raw_hash_field = StringHasher::HashSequentialString_u8(
                chars,
                length,
                seed,
                std::ptr::null_mut::<__Cr_optional_15d95<bool>>(),
            );
        }
        // Note: this is a lookup-only function. When `Char` is uint16_t but the
        // content is all-ASCII, lookups still hit existing one-byte entries via
        // cross-encoding equality in SequentialStringKey::IsMatch. On a miss we
        // return kNotFound; the caller falls back to StringTable::LookupString,
        // which threads the hasher's IsOnly8Bit answer down to
        // NewInternalizedStringImpl so the new entry is allocated as a one-byte
        // internalized string when the content fits.
        let mut key = SequentialStringKey::<u8>::new(
            raw_hash_field as i32,
            base_Vector_d161b::<u8>::new_T_usize(chars, length as usize),
            false,
        );
        // String could be an array index.
        if Name::ContainsCachedArrayIndex(raw_hash_field) {
            return Smi::FromInt(StringHasher::DecodeArrayIndexFromHashField_HashSeed(raw_hash_field, seed) as i32)
                .base
                .ptr();
        }
        if Name::IsIntegerIndex(raw_hash_field) {
            // It is an index, but it's not cached.
            return Smi::FromInt(kUnsupported).base.ptr();
        }
        let string_table_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*Isolate::string_table(isolate)).data_.base,
            memory_order_acquire,
        );
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_Isolate_OneByteStringKey_ptr(
            Self::table(string_table_data) as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            &raw mut key,
            StringTableKey::hash(&raw const key.base),
        );
        if entry.is_not_found() {
            // A string that's not an array index, and not in the string table,
            // cannot have been used as a property name before.
            return Smi::FromInt(kNotFound).base.ptr();
        }
        let internalized = internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
            StringTable_OffHeapStringHashSet::GetKey(
                Self::table(string_table_data),
                PtrComprCageBase::new_Isolate_ptr(isolate),
                entry,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // string can be internalized here, if another thread internalized it.
        // If we found and entry in the string table and string is not internalized,
        // there is no way that it can transition to internalized later on. So a last
        // check here is sufficient.
        if !IsInternalizedString_Tagged_HeapObject(string.base) {
            SetInternalizedReference(isolate, string, internalized);
        }
        internalized.base.base.ptr()
    }

    pub unsafe fn TryStringToIndexOrLookupExisting_u16(
        isolate: *mut Isolate,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        source: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        start: usize,
    ) -> usize {
        // TODO(leszeks): This method doesn't really belong on StringTable::Data.
        // Ideally it would be a free function in an anonymous namespace, but that
        // causes issues around method and class visibility.

        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let length = String_::length(string.op_arrow());
        // The source hash is usable if it is not from a sliced string.
        // For sliced strings we need to recalculate the hash from the given offset
        // with the correct length.
        let is_source_hash_usable = start == 0 && length == String_::length(source.op_arrow());
        // First check if the string constains a forwarding index.
        let mut raw_hash_field = Name::raw_hash_field_AcquireLoadTag(source.op_arrow() as *const Name, kAcquireLoad);
        if Name::IsInternalizedForwardingIndex(raw_hash_field) && is_source_hash_usable {
            let index =
                BitField_u32_4_28::base_decode_u32_f0a0f::<{ base_kMask_d2c8d }, { base_kShift_148a0 }>(raw_hash_field)
                    as i32;
            let internalized = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<
                InternalizedString,
            >(StringForwardingTable::GetForwardString(
                Isolate::string_forwarding_table(isolate),
                PtrComprCageBase::new_Isolate_ptr(isolate),
                index,
            ));
            return internalized.base.base.ptr();
        }
        let seed = HashSeed::new_Isolate_ptr(isolate);
        rt::local!(buffer, CharBuffer<u16>);
        CharBuffer::<u16>::ctor(buffer);
        let _buffer = rt::guard(buffer);
        let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate);
        let _access_guard = rt::guard(&raw mut access_guard);
        let chars: *const u16 = if IsConsString(source.base) {
            let dest = CharBuffer::<u16>::Reset(buffer, length as usize);
            if !TryCopyConsStringDirect_u16(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                    source,
                    SourceLocation::CurrentIfDebug(),
                ),
                dest,
                &raw const no_gc,
                &raw const access_guard,
            ) {
                String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
                    source,
                    dest.data(),
                    0,
                    length,
                    &raw const access_guard,
                );
            }
            dest.data()
        } else {
            String_::GetDirectStringChars_u16(source.op_arrow(), &raw const no_gc, &raw const access_guard).add(start)
        };
        if !Name::IsHashFieldComputed(raw_hash_field) || !is_source_hash_usable {
            raw_hash_field = StringHasher::HashSequentialString_u16(
                chars,
                length,
                seed,
                std::ptr::null_mut::<__Cr_optional_15d95<bool>>(),
            );
        }
        // Note: this is a lookup-only function. When `Char` is uint16_t but the
        // content is all-ASCII, lookups still hit existing one-byte entries via
        // cross-encoding equality in SequentialStringKey::IsMatch. On a miss we
        // return kNotFound; the caller falls back to StringTable::LookupString,
        // which threads the hasher's IsOnly8Bit answer down to
        // NewInternalizedStringImpl so the new entry is allocated as a one-byte
        // internalized string when the content fits.
        let mut key = SequentialStringKey::<u16>::new_Vector_const_u16(
            raw_hash_field as i32,
            base_Vector_d161b::<u16>::new_T_usize(chars, length as usize),
            false,
        );
        // String could be an array index.
        if Name::ContainsCachedArrayIndex(raw_hash_field) {
            return Smi::FromInt(StringHasher::DecodeArrayIndexFromHashField_HashSeed(raw_hash_field, seed) as i32)
                .base
                .ptr();
        }
        if Name::IsIntegerIndex(raw_hash_field) {
            // It is an index, but it's not cached.
            return Smi::FromInt(kUnsupported).base.ptr();
        }
        let string_table_data = __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*Isolate::string_table(isolate)).data_.base,
            memory_order_acquire,
        );
        let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindEntry_Isolate_TwoByteStringKey_ptr(
            Self::table(string_table_data) as *const OffHeapHashTableBase_OffHeapStringHashSet,
            isolate,
            &raw mut key,
            StringTableKey::hash(&raw const key.base),
        );
        if entry.is_not_found() {
            // A string that's not an array index, and not in the string table,
            // cannot have been used as a property name before.
            return Smi::FromInt(kNotFound).base.ptr();
        }
        let internalized = internal_Cast_Tagged_Object_SourceLocation_520_19179::<InternalizedString>(
            StringTable_OffHeapStringHashSet::GetKey(
                Self::table(string_table_data),
                PtrComprCageBase::new_Isolate_ptr(isolate),
                entry,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        // string can be internalized here, if another thread internalized it.
        // If we found and entry in the string table and string is not internalized,
        // there is no way that it can transition to internalized later on. So a last
        // check here is sufficient.
        if !IsInternalizedString_Tagged_HeapObject(string.base) {
            SetInternalizedReference(isolate, string, internalized);
        }
        internalized.base.base.ptr()
    }
}

impl StringTable {
    /// {raw_string} must be a tagged String pointer.
    /// Returns a tagged pointer: either a Smi if the string is an array index, an
    /// internalized string, or a Smi sentinel.
    pub unsafe fn TryStringToIndexOrLookupExisting(isolate: *mut Isolate, raw_string: usize) -> usize {
        let string = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            Tagged_Object::new_usize(raw_string),
            SourceLocation::CurrentIfDebug(),
        );
        if IsInternalizedString_Tagged_HeapObject(string.base) {
            // string could be internalized, if the string table is shared and another
            // thread internalized it.
            return raw_string;
        }
        // Valid array indices are >= 0, so they cannot be mixed up with any of
        // the result sentinels, which are negative.
        let mut start: usize = 0;
        let mut source = string;
        if IsSlicedString_Tagged_HeapObject(source.base) {
            let sliced = internal_Cast_T_SourceLocation_520_d1ea1::<String_, SlicedString>(
                source,
                SourceLocation::CurrentIfDebug(),
            );
            start = SlicedString::offset(sliced.op_arrow()) as usize;
            source = SlicedString::parent(sliced.op_arrow());
        } else if IsConsString(source.base) && String_::IsFlat(source.op_arrow()) {
            source = ConsString::first(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, ConsString>(
                    source,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        }
        if IsThinString_Tagged_HeapObject(source.base) {
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_op_assign_T_758_80109::<InternalizedString>(
                &raw mut source,
                ThinString::actual(
                    internal_Cast_T_SourceLocation_520_d1ea1::<String_, ThinString>(
                        source,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
            );
            if String_::length(string.op_arrow()) == String_::length(source.op_arrow()) {
                return source.base.base.ptr();
            }
        }
        if String_::IsOneByteRepresentation(source.op_arrow()) {
            return StringTable_Data::TryStringToIndexOrLookupExisting_u8(isolate, string, source, start);
        }
        StringTable_Data::TryStringToIndexOrLookupExisting_u16(isolate, string, source, start)
    }

    /// Insert a range of strings. Only for use during isolate deserialization.
    pub unsafe fn InsertForIsolateDeserialization(
        this: *mut Self,
        isolate: *mut Isolate,
        strings: *const base_Vector_02473<DirectHandle<InternalizedString>>,
    ) {
        let length = (*strings).size() as i32;
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_Isolate_ptr(isolate), length);
            for s in rt::each((*strings).begin(), (*strings).end()) {
                let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindInsertionEntry(
                    StringTable_Data::table(data) as *const OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    Name::EnsureHash((*s).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name),
                );
                OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_InternalizedString(
                    StringTable_Data::table(data) as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                    (*s).internal_op_deref_const_6bcd5(),
                );
            }
        }
    }

    /// Insert the single empty string. Only for use during heap bootstrapping.
    pub unsafe fn InsertEmptyStringForBootstrapping(this: *mut Self, isolate: *mut Isolate) {
        {
            let _table_write_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).write_mutex_));
            let data = Self::EnsureCapacity(this, PtrComprCageBase::new_Isolate_ptr(isolate), 1);
            let empty_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
            let hash =
                Name::EnsureHash(empty_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name);
            let entry = OffHeapHashTableBase_OffHeapStringHashSet::FindInsertionEntry(
                StringTable_Data::table(data) as *const OffHeapHashTableBase_OffHeapStringHashSet,
                PtrComprCageBase::new_Isolate_ptr(isolate),
                hash,
            );
            OffHeapHashTableBase_OffHeapStringHashSet::AddAt_Tagged_String_(
                StringTable_Data::table(data) as *mut OffHeapHashTableBase_OffHeapStringHashSet,
                PtrComprCageBase::new_Isolate_ptr(isolate),
                entry,
                empty_string.internal_op_deref_const_6bcd5(),
            );
        }
    }

    pub unsafe fn Print(this: *const Self, cage_base: PtrComprCageBase) {
        StringTable_Data::Print(
            __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).data_.base,
                memory_order_acquire,
            ),
            cage_base,
        );
    }

    pub unsafe fn GetCurrentMemoryUsage(this: *const Self) -> usize {
        size_of::<Self>().wrapping_add(StringTable_Data::GetCurrentMemoryUsage(
            __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).data_.base,
                memory_order_acquire,
            ),
        ))
    }

    /// The following methods must be called either while holding the write lock,
    /// or while in a Heap safepoint.
    pub unsafe fn IterateElements(this: *mut Self, visitor: *mut RootVisitor) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        StringTable_Data::IterateElements(
            __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).data_.base,
                memory_order_relaxed,
            ),
            visitor,
        );
    }

    pub unsafe fn IterateElementsRange(this: *mut Self, visitor: *mut RootVisitor, start: i32, end: i32) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        StringTable_Data::IterateElementsRange(
            __atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).data_.base,
                memory_order_relaxed,
            ),
            visitor,
            start,
            end,
        );
    }

    pub unsafe fn DropOldData(this: *mut Self) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        StringTable_Data::DropPreviousData(__atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).data_.base,
            memory_order_relaxed,
        ));
    }

    pub unsafe fn NotifyElementsRemoved(this: *mut Self, count: i32) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        OffHeapHashTableBase_OffHeapStringHashSet::ElementsRemoved(
            StringTable_Data::table(__atomic_base_Data_ptr_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).data_.base,
                memory_order_relaxed,
            )) as *mut OffHeapHashTableBase_OffHeapStringHashSet,
            count,
        );
    }
}

// Has to be the last include (doesn't have include guards):

/// A generic key for lookups into the string table, which allows heteromorphic
/// lookup and on-demand creation of new strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableKey_vtable {
    pub destroy: unsafe fn(*mut StringTableKey),
    pub delete: unsafe fn(*mut StringTableKey),
    pub IsThinString: unsafe fn(*mut StringTableKey) -> bool,
    pub UnwrapThinString:
        unsafe fn(*mut StringTableKey) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableKey {
    pub vptr: *const rt::Table,
    pub raw_hash_field_: u32,
    pub length_: u32,
}

pub static StringTableKey_VTABLE: rt::Const<(rt::VTable<StringTableKey_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringTableKey_vtable {
        destroy: StringTableKey::dtor,
        delete: |p0| unsafe {
            StringTableKey::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsThinString: StringTableKey::IsThinString,
        UnwrapThinString: StringTableKey::UnwrapThinString,
    },
},));

impl StringTableKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn raw_hash_field(this: *const Self) -> u32 { (*this).raw_hash_field_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length_ }

    #[inline]
    pub unsafe fn IsThinString(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn UnwrapThinString(this: *mut Self) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject> {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// StringTable, for internalizing strings. The Lookup methods are designed to be
/// thread-safe, in combination with GC safepoints.
///
/// The string table layout is defined by its Data implementation class, see
/// StringTable::Data for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTable {
    pub data_: __Cr_atomic_d8969<*mut StringTable_Data>,
    /// Write mutex is mutable so that readers of concurrently mutated values (e.g.
    /// NumberOfElements) are allowed to lock it while staying const.
    pub write_mutex_: Mutex,
    pub isolate_: *mut Isolate,
}

impl StringTable {
    #[inline]
    pub unsafe fn deleted_element() -> Tagged_Smi { Smi::FromInt(1) }
}
