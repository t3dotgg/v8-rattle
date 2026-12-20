// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/code-memory-access-inl.h, src/common/code-memory-access.cc, src/common/code-memory-access.h

use crate::include::v8_platform::{
    PageAllocator_Permission, PageAllocator_vtable, ThreadIsolatedAllocator, ThreadIsolatedAllocator_vtable,
    page_permissions,
};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_JitPageReference_0,
    __optional_move_base_RwxMemoryWriteScope_0, __optional_storage_base_JitPageReference, optional_43c3,
    optional_MutexGuard,
};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_const_iterator_0dae, __tree_const_iterator_7fff, __tree_iterator_1fab,
    __tree_iterator_a99e, __tree_node_8e5b, __tree_node_93b1,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator,
    map_usize_83d6, map_usize_eb65,
};
use crate::opaque::__value_type;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, CmpGTImpl_usize_usize, CmpLEImpl_usize_usize, V8_Fatal,
    base_CmpEQImpl_T_T_424_a50cb,
};
use crate::src::base::memory::{Memory, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::common::globals::{RelaxedStoreTag, ReleaseStoreTag, WasmCodePointer, kClearedFreeMemoryValue};
use crate::src::common::ptr_compr::{MainCage, TrustedCage, V8HeapCompressionSchemeImpl, WriteMaybeUnalignedValue};
use crate::src::copies::base::logging::{CmpEQImpl_3d85, CmpEQImpl_usize_i32, CmpGEImpl_i32_usize, CmpNEImpl_9327};
use crate::src::flags::flags::v8_flags;
use crate::src::libplatform::default_thread_isolated_allocator::DefaultThreadIsolatedAllocator;
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{
    TaggedField, TaggedField_Code_4_2c4d, TaggedField_Map, TaggedField_MapWord, TaggedField_Smi_4,
    TaggedField_TrustedByteArray_9d67,
};
use crate::src::utils::allocation::GetPlatformPageAllocator;
use crate::src::utils::memcopy::CopyBytes;
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};

impl RwxMemoryWriteScope {
    // Include the non-inl header before the rest of the headers.

    /// The comment argument is used only for ensuring that explanation about why
    /// the scope is needed is given at particular use case.
    #[inline(always)]
    pub unsafe fn new(comment: *const i8) -> Self {
        let this = Self { _empty: 0 };
        if !(*v8_flags.p()).jitless.to_bool() || (*v8_flags.p()).force_memory_protection_keys.to_bool() {
            Self::SetWritable();
        }
        this
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*v8_flags.p()).jitless.to_bool() || (*v8_flags.p()).force_memory_protection_keys.to_bool() {
            Self::SetExecutable();
        }
    }
}

impl WritableJitAllocation {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_dtor_a26f3(&raw mut (*this).page_ref_);
        __Cr_optional_695cf::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::__Cr_dtor_36c17(
            &raw mut (*this).write_scope_,
        );
    }

    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        addr: usize,
        size: usize,
        type_: ThreadIsolation_JitAllocationType,
        source: WritableJitAllocation_JitAllocationSource,
        enforce_write_api: bool,
    ) {
        (*this).address_ = addr;
        (*this).write_scope_ =
            __Cr_optional_695cf::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::new_i8_array_ref_0(
                c"WritableJitAllocation".as_ptr() as *const [i8; 22],
            );
        (*this).page_ref_ = {
            rt::temp!(t_1, ThreadIsolation_JitPageReference);
            ThreadIsolation::LookupJitPage(t_1.p(), addr, size);
            __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::new_JitPageReference_0(t_1.live())
        };
        (*this).allocation_ = *if source == writable_jit_allocation_jit_allocation_source::kRegister {
            ThreadIsolation_JitPageReference::RegisterAllocation(__Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_op_arrow_85e75(&raw mut (*this).page_ref_), addr, size, type_)
        } else {
            ThreadIsolation_JitPageReference::LookupAllocation(__Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_op_arrow_85e75(&raw mut (*this).page_ref_), addr, size, type_)
        };
        (*this).enforce_write_api_ = enforce_write_api;
        // Suppress -Wunused-private-field warning.
    }

    /// Used for non-executable memory.
    #[inline(always)]
    pub unsafe fn new_JitAllocationType(
        addr: usize,
        size: usize,
        type_: ThreadIsolation_JitAllocationType,
        enforce_write_api: bool,
    ) -> Self {
        Self { address_: addr, write_scope_: __Cr_optional_695cf::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::__Cr_new_5e35f(), page_ref_: __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_new_5e35f(), allocation_: ThreadIsolation_JitAllocation::new(size, type_), enforce_write_api_: enforce_write_api }
    }

    /// WritableJitAllocations are used during reloc iteration. But in some
    /// cases, we relocate code off-heap, e.g. when growing AssemblerBuffers.
    /// This function creates a WritableJitAllocation that doesn't unlock the
    /// executable memory.
    #[inline(always)]
    pub unsafe fn ForNonExecutableMemory(
        ret: *mut Self,
        addr: usize,
        size: usize,
        type_: ThreadIsolation_JitAllocationType,
    ) {
        *ret = Self::new_JitAllocationType(addr, size, type_, false);
    }

    /// Used for patchable baseline JIT.
    #[inline(always)]
    pub unsafe fn new(addr: usize, size: usize) -> Self {
        Self { address_: addr, write_scope_: __Cr_optional_695cf::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::new_i8_array_ref_0(c"WritableJitAllocation".as_ptr() as *const [i8; 22]), page_ref_: __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_new_5e35f(), allocation_: ThreadIsolation_JitAllocation::new(size, thread_isolation_jit_allocation_type::kInstructionStream), enforce_write_api_: false }
    }

    #[inline(always)]
    pub unsafe fn ForPatchableBaselineJIT(ret: *mut Self, addr: usize, size: usize) { *ret = Self::new(addr, size); }

    /// In DEBUG mode, we only make RWX memory writable during the write operations
    /// themselves to ensure that all writes go through this object.
    /// This function returns a write scope that can be used for these writes.
    #[inline(always)]
    pub unsafe fn WriteScopeForApiEnforcement(
        ret: *mut __Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>,
        this: *const Self,
    ) {
        *ret = __Cr_optional_695cf::<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>::__Cr_new_5e35f();
    }
}

impl WritableJumpTablePair {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        (*this).writable_jump_table_ = WritableJitAllocation::new_JitAllocationType(
            jump_table_address,
            jump_table_size,
            thread_isolation_jit_allocation_type::kWasmJumpTable,
            true,
        );
        (*this).writable_far_jump_table_ = WritableJitAllocation::new_JitAllocationType(
            far_jump_table_address,
            far_jump_table_size,
            thread_isolation_jit_allocation_type::kWasmFarJumpTable,
            true,
        );
        _ = RwxMemoryWriteScope::new(c"WritableJumpTablePair".as_ptr());
        (*this).jump_table_pages_ = {
            rt::temp!(t_1, pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>);
            ThreadIsolation::SplitJitPages(
                t_1.p(),
                far_jump_table_address,
                far_jump_table_size,
                jump_table_address,
                jump_table_size,
            );
            optional_43c3::new_e226(t_1.live())
        };
        rt::check!(ThreadIsolation_JitPageReference::Contains(&raw const (*optional_43c3::__Cr_value_cdb01(&raw mut (*this).jump_table_pages_)).second, jump_table_address, jump_table_size, thread_isolation_jit_allocation_type::kWasmJumpTable), V8_Fatal, c"jump_table_pages_.value().second.Contains( jump_table_address, jump_table_size, ThreadIsolation::JitAllocationType::kWasmJumpTable)");
        rt::check!(ThreadIsolation_JitPageReference::Contains(&raw const (*optional_43c3::__Cr_value_cdb01(&raw mut (*this).jump_table_pages_)).first, far_jump_table_address, far_jump_table_size, thread_isolation_jit_allocation_type::kWasmFarJumpTable), V8_Fatal, c"jump_table_pages_.value().first.Contains( far_jump_table_address, far_jump_table_size, ThreadIsolation::JitAllocationType::kWasmFarJumpTable)");
    }
}

impl WritableJitAllocation {
    /// Writes a header slot either as a primitive or as a Tagged value.
    /// Important: this function will not trigger a write barrier by itself,
    /// since we want to keep the code running with write access to executable
    /// memory to a minimum. You should trigger the write barriers after this
    /// function goes out of scope.
    #[inline(always)]
    pub unsafe fn WriteHeaderSlot_u32_12(this: *mut Self, value: u32) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // This assert is no strict requirement, it just guards against
        // non-implemented functionality.
        WriteMaybeUnalignedValue::<u32>((*this).address_.wrapping_add(12), value);
    }

    #[inline(always)]
    pub unsafe fn WriteHeaderSlot_MapWord_0(this: *mut Self, value: MapWord) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // This assert is no strict requirement, it just guards against
        // non-implemented functionality.
        TaggedField_MapWord::Relaxed_Store_Map_Word(HeapObject::FromAddress((*this).address_), value);
    }

    #[inline(always)]
    pub unsafe fn WriteHeaderSlot_Smi_4(this: *mut Self, value: Tagged_Smi, p2: ReleaseStoreTag) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        // These asserts are no strict requirements, they just guard against
        // non-implemented functionality.
        TaggedField_Smi_4::Release_Store(HeapObject::FromAddress((*this).address_), value);
    }

    #[inline(always)]
    pub unsafe fn WriteHeaderSlot_Map_0(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        p2: RelaxedStoreTag,
    ) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        TaggedField_Map::Relaxed_Store_Map_Word_Tagged_Map(HeapObject::FromAddress((*this).address_), value);
    }

    #[inline(always)]
    pub unsafe fn WriteProtectedPointerHeaderSlot<const N: i32, const OFFSET: usize>(
        this: *mut Self,
        value: Tagged_Object,
        p2: RelaxedStoreTag,
    ) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        TaggedField::<Object, N, V8HeapCompressionSchemeImpl<TrustedCage>>::Relaxed_Store_Tagged_Object::<OFFSET>(
            HeapObject::FromAddress((*this).address_),
            value,
        );
    }

    #[inline(always)]
    pub unsafe fn WriteUnalignedValue<T: Copy>(this: *mut Self, address: usize, value: T) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        base_WriteUnalignedValue_usize_T_53_e5471::<T>(address, value);
    }

    #[inline(always)]
    pub unsafe fn WriteValue<T: Copy>(this: *mut Self, address: usize, value: T) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        *Memory::<T>(address) = value;
    }

    #[inline(always)]
    pub unsafe fn WriteProtectedPointerHeaderSlot_TrustedByteArray_8(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
        p2: RelaxedStoreTag,
    ) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        TaggedField_TrustedByteArray_9d67::Relaxed_Store::<8>(HeapObject::FromAddress((*this).address_), value);
    }

    #[inline(always)]
    pub unsafe fn WriteProtectedPointerHeaderSlot_Code_4(
        this: *mut Self,
        value: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        p2: ReleaseStoreTag,
    ) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        TaggedField_Code_4_2c4d::Release_Store_Tagged_Code(HeapObject::FromAddress((*this).address_), value);
    }

    #[inline(always)]
    pub unsafe fn WriteHeaderSlot_Object(this: *mut Self, address: usize, value: Tagged_Object, tag: RelaxedStoreTag) {
        let _cmp = base_CmpEQImpl_T_T_424_a50cb(
            (*this).allocation_.Type(),
            thread_isolation_jit_allocation_type::kInstructionStream,
        );
        rt::check!(_cmp, V8_Fatal, c"allocation_.Type() == ThreadIsolation::JitAllocationType::kInstructionStream");
        let offset = address.wrapping_sub((*this).address_);
        match offset {
            4 /* kCodeOffset */ => {
                Self::WriteProtectedPointerHeaderSlot::<4, 4>(this, value, tag);
            }
            8 /* kRelocationInfoOffset */ => {
                Self::WriteProtectedPointerHeaderSlot::<8, 8>(this, value, tag);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline(always)]
    pub unsafe fn WriteValue_usize(this: *mut Self, address: usize, value: usize, p3: RelaxedStoreTag) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        __atomic_base_usize_0::store(
            &raw mut (*(address as *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>)).base.base,
            value,
            memory_order_relaxed,
        );
    }

    /// CopyCode and CopyData have the same implementation at the moment, but
    /// they will diverge once we implement validation.
    #[inline(always)]
    pub unsafe fn CopyCode(this: *mut Self, dst_offset: usize, src: *const u8, num_bytes: usize) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        CopyBytes::<u8>((*this).address_.wrapping_add(dst_offset) as *mut u8, src, num_bytes);
    }

    #[inline(always)]
    pub unsafe fn CopyData(this: *mut Self, dst_offset: usize, src: *const u8, num_bytes: usize) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        CopyBytes::<u8>((*this).address_.wrapping_add(dst_offset) as *mut u8, src, num_bytes);
    }

    #[inline(always)]
    pub unsafe fn ClearBytes(this: *mut Self, offset: usize, len: usize) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        rt::memset((*this).address_.wrapping_add(offset) as *mut rt::c_void, 0i32, len);
    }
}

impl WritableJitPage {
    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        ThreadIsolation_JitPageReference::dtor(&raw mut (*this).page_ref_);
        RwxMemoryWriteScope::dtor(&raw mut (*this).write_scope_);
    }

    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, addr: usize, size: usize) {
        _ = RwxMemoryWriteScope::new(c"WritableJitPage".as_ptr());
        ThreadIsolation::LookupJitPage(&raw mut (*this).page_ref_, addr, size);
    }

    #[inline(always)]
    pub unsafe fn LookupAllocationContaining(ret: *mut WritableJitAllocation, this: *mut Self, addr: usize) {
        let pair = ThreadIsolation_JitPageReference::AllocationContaining(&raw mut (*this).page_ref_, addr);
        *ret = WritableJitAllocation::new_JitAllocationType(
            pair.first,
            (*pair.second).Size(),
            (*pair.second).Type(),
            false,
        );
    }

    #[inline(always)]
    pub unsafe fn FreeRange(ret: *mut WritableFreeSpace, this: *mut Self, addr: usize, size: usize) {
        ThreadIsolation_JitPageReference::UnregisterRange(&raw mut (*this).page_ref_, addr, size);
        *ret = WritableFreeSpace::new(addr, size, true);
    }
}

impl WritableFreeSpace {
    /// This function can be used to create a WritableFreeSpace object for
    /// non-executable memory only, i.e. it won't perform CFI validation and
    /// doesn't unlock the code space.
    /// For executable memory, use the WritableJitPage::FreeRange function.
    #[inline(always)]
    pub unsafe fn ForNonExecutableMemory(ret: *mut Self, addr: usize, size: usize) {
        *ret = Self::new(addr, size, false);
    }

    #[inline(always)]
    pub unsafe fn new(addr: usize, size: usize, executable: bool) -> Self {
        Self { address_: addr, size_: size as i32, executable_: executable }
    }

    #[inline(always)]
    pub unsafe fn WriteHeaderSlot_Map_0(
        this: *const Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        p2: RelaxedStoreTag,
    ) {
        let object = HeapObject::FromAddress((*this).address_);
        // TODO(v8:13355): add validation before the write.
        TaggedField_Map::Relaxed_Store_Map_Word_Tagged_Map(object, value);
    }

    #[inline(always)]
    pub unsafe fn WriteHeaderSlot<const N: i32, const OFFSET: usize>(
        this: *const Self,
        value: Tagged_Smi,
        p2: RelaxedStoreTag,
    ) {
        let object = HeapObject::FromAddress((*this).address_);
        // TODO(v8:13355): add validation before the write.
        TaggedField::<Smi, N, V8HeapCompressionSchemeImpl<MainCage>>::Relaxed_Store_Tagged_Smi::<OFFSET>(object, value);
    }

    pub unsafe fn ClearTagged<const OFFSET: usize>(this: *const Self, count: usize) {
        let start = (*this).address_.wrapping_add(OFFSET);
        // TODO(v8:13355): add validation before the write.
        MemsetTagged_T::<CompressedObjectSlot>(
            CompressedObjectSlot::new(start).base,
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(Tagged_Object::new_usize(
                kClearedFreeMemoryValue,
            )),
            count,
        );
    }
}

impl RwxMemoryWriteScope {
    /// Returns true if current configuration supports fast write-protection of
    /// executable pages.
    #[inline(always)]
    pub unsafe fn IsSupported() -> bool { ThreadIsolation::PkeyIsAvailable() }

    /// {SetWritable} and {SetExecutable} implicitly enters/exits the scope.
    /// These methods are exposed only for the purpose of implementing other
    /// scope classes that affect executable pages permissions.
    #[inline(always)]
    pub unsafe fn SetWritable() {
        if !Self::IsSupported() {
            return;
        }
        MemoryProtectionKey::SetPermissionsForKey(ThreadIsolation::pkey(), MemoryProtectionKey::kNoRestrictions);
    }

    #[inline(always)]
    pub unsafe fn SetExecutable() {
        if !Self::IsSupported() {
            return;
        }
        MemoryProtectionKey::SetPermissionsForKey(ThreadIsolation::pkey(), MemoryProtectionKey::kDisableWrite);
    }
}

pub static ThreadIsolation_trusted_data_: rt::Global<ThreadIsolation_TrustedData> = rt::Global::zeroed();

pub unsafe fn start_ThreadIsolation_trusted_data_() {
    ThreadIsolation_TrustedData::ctor(ThreadIsolation_trusted_data_.p());
}

impl RwxMemoryWriteScope {
    pub unsafe fn memory_protection_key() -> i32 { ThreadIsolation::pkey() }

    pub unsafe fn IsPKUWritable() -> bool {
        MemoryProtectionKey::GetKeyPermission(ThreadIsolation::pkey()) == MemoryProtectionKey::kNoRestrictions
    }
}

impl RwxMemoryWriteScopeForTesting {
    pub unsafe fn ctor(this: *mut Self) { _ = RwxMemoryWriteScope::new(c"For Testing".as_ptr()); }

    pub unsafe fn dtor(this: *mut Self) { RwxMemoryWriteScope::dtor(this as *mut RwxMemoryWriteScope); }
}

impl ThreadIsolation {
    pub unsafe fn Enabled() -> bool { !Self::allocator().is_null() }

    /// Allocate and construct C++ objects using memory backed by the
    /// ThreadIsolated allocator.
    pub unsafe fn ConstructNew_ecc9(ptr: *mut *mut map_usize_83d6) {
        if Self::Enabled() {
            let this_1 = (*ThreadIsolation_trusted_data_.p()).allocator_;
            *ptr = DefaultThreadIsolatedAllocator::Allocate(
                this_1 as *mut DefaultThreadIsolatedAllocator,
                size_of::<map_usize_83d6>(),
            ) as *mut map_usize_83d6;
            if (*ptr).is_null() {
                return;
            }
            map_usize_83d6::ctor(*ptr);
        } else {
            let p_3 = rt::operator_new(size_of::<map_usize_83d6>()) as *mut map_usize_83d6;
            map_usize_83d6::ctor(p_3);
            *ptr = p_3;
        }
    }

    pub unsafe fn ConstructNew_Mutex(ptr: *mut *mut Mutex) {
        if Self::Enabled() {
            let this_1 = (*ThreadIsolation_trusted_data_.p()).allocator_;
            *ptr = DefaultThreadIsolatedAllocator::Allocate(
                this_1 as *mut DefaultThreadIsolatedAllocator,
                size_of::<Mutex>(),
            ) as *mut Mutex;
            if (*ptr).is_null() {
                return;
            }
            Mutex::ctor(*ptr);
        } else {
            let p_3 = rt::operator_new(size_of::<Mutex>()) as *mut Mutex;
            Mutex::ctor(p_3);
            *ptr = p_3;
        }
    }

    pub unsafe fn ConstructNew_JitPage_usize_ref(ptr: *mut *mut ThreadIsolation_JitPage, args: *mut usize) {
        if Self::Enabled() {
            let this_1 = (*ThreadIsolation_trusted_data_.p()).allocator_;
            *ptr = DefaultThreadIsolatedAllocator::Allocate(
                this_1 as *mut DefaultThreadIsolatedAllocator,
                size_of::<ThreadIsolation_JitPage>(),
            ) as *mut ThreadIsolation_JitPage;
            if (*ptr).is_null() {
                return;
            }
            ThreadIsolation_JitPage::ctor(*ptr, *args);
        } else {
            let p_3 = rt::operator_new(size_of::<ThreadIsolation_JitPage>()) as *mut ThreadIsolation_JitPage;
            ThreadIsolation_JitPage::ctor(p_3, *args);
            *ptr = p_3;
        }
    }

    pub unsafe fn Delete_3cbf(ptr: *mut map_usize_83d6) {
        if Self::Enabled() {
            map_usize_83d6::__Cr_dtor_2dc5f(ptr);
            let this_1 = (*ThreadIsolation_trusted_data_.p()).allocator_;
            DefaultThreadIsolatedAllocator::Free(this_1 as *mut DefaultThreadIsolatedAllocator, ptr as *mut rt::c_void);
        } else if !ptr.is_null() {
            map_usize_83d6::__Cr_dtor_2dc5f(ptr);
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }

    pub unsafe fn Delete_Mutex(ptr: *mut Mutex) {
        if Self::Enabled() {
            Mutex::dtor(ptr);
            let this_1 = (*ThreadIsolation_trusted_data_.p()).allocator_;
            DefaultThreadIsolatedAllocator::Free(this_1 as *mut DefaultThreadIsolatedAllocator, ptr as *mut rt::c_void);
        } else if !ptr.is_null() {
            Mutex::dtor(ptr);
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }

    pub unsafe fn Delete_JitPage(ptr: *mut ThreadIsolation_JitPage) {
        if Self::Enabled() {
            ThreadIsolation_JitPage::dtor(ptr);
            let this_1 = (*ThreadIsolation_trusted_data_.p()).allocator_;
            DefaultThreadIsolatedAllocator::Free(this_1 as *mut DefaultThreadIsolatedAllocator, ptr as *mut rt::c_void);
        } else if !ptr.is_null() {
            ThreadIsolation_JitPage::dtor(ptr);
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }

    pub unsafe fn Initialize(thread_isolated_allocator: *mut ThreadIsolatedAllocator) {
        (*ThreadIsolation_trusted_data_.p()).initialized_ = true;
        let mut enable = !thread_isolated_allocator.is_null();
        if (*v8_flags.p()).jitless.to_bool() {
            enable = (*v8_flags.p()).force_memory_protection_keys.to_bool();
        }
        if !(*v8_flags.p()).memory_protection_keys.to_bool() || !MemoryProtectionKey::HasMemoryProtectionKeyAPIs() {
            enable = false;
        }
        if enable {
            (*ThreadIsolation_trusted_data_.p()).allocator_ = thread_isolated_allocator;
            let this_1 = (*ThreadIsolation_trusted_data_.p()).allocator_ as *const ThreadIsolatedAllocator;
            (*ThreadIsolation_trusted_data_.p()).pkey_ =
                ((**(this_1 as *const *const ThreadIsolatedAllocator_vtable)).Pkey)(this_1);
            // We need to inform our MemoryProtectionKey class that there was an
            // externally-allocated pkey that we will be using. This is necessary for
            // signal handlers to have access to memory protected with this key. For
            // more details see https://crbug.com/416209124.
            MemoryProtectionKey::RegisterExternallyAllocatedKey((*ThreadIsolation_trusted_data_.p()).pkey_);
        }
        {
            // We need to allocate the memory for jit page tracking even if we don't
            // enable the ThreadIsolation protections.
            let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize thread isolation.".as_ptr()));
            Self::ConstructNew_Mutex(&raw mut (*ThreadIsolation_trusted_data_.p()).jit_pages_mutex_);
            Self::ConstructNew_ecc9(&raw mut (*ThreadIsolation_trusted_data_.p()).jit_pages_);
        }
        rt::check!(
            !(*v8_flags.p()).force_memory_protection_keys.to_bool() || enable,
            V8_Fatal,
            c"v8_flags.force_memory_protection_keys implies enable"
        );
        if !enable {
            return;
        }
        // Check that our compile time assumed page size that we use for padding was
        // large enough.
        let this_2 = GetPlatformPageAllocator();
        let _cmp =
            CmpGEImpl_i32_usize(0x1000, ((**(this_2 as *const *const PageAllocator_vtable)).CommitPageSize)(this_2));
        rt::check!(_cmp, V8_Fatal, c"0x1000 >= GetPlatformPageAllocator()->CommitPageSize()");
        // TODO(sroettger): make this immutable once there's OS support.
        let success = MemoryProtectionKey::SetPermissionsAndKey(
            AddressRegion::new_usize(
                ThreadIsolation_trusted_data_.p() as usize,
                size_of::<ThreadIsolation_TrustedData>(),
            ),
            page_permissions::kRead,
            MemoryProtectionKey::kDefaultProtectionKey,
        );
        rt::check!(
            !(*v8_flags.p()).force_memory_protection_keys.to_bool() || success,
            V8_Fatal,
            c"v8_flags.force_memory_protection_keys implies success"
        );
    }

    pub unsafe fn TearDown() {
        rt::check!(Self::initialized(), V8_Fatal, c"initialized()");
        if Self::Enabled() {
            rt::check!(MemoryProtectionKey::SetPermissionsAndKey(AddressRegion::new_usize(ThreadIsolation_trusted_data_.p() as usize, size_of::<ThreadIsolation_TrustedData>()), page_permissions::kReadWrite, MemoryProtectionKey::kDefaultProtectionKey), V8_Fatal, c"base::MemoryProtectionKey::SetPermissionsAndKey( {reinterpret_cast<Address>(&trusted_data_), sizeof(trusted_data_)}, PagePermissions::kReadWrite, base::MemoryProtectionKey::kDefaultProtectionKey)");
        }
        rt::check!(
            !(*ThreadIsolation_trusted_data_.p()).jit_pages_.is_null(),
            V8_Fatal,
            c"(trusted_data_.jit_pages_) != nullptr"
        );
        rt::check!(
            map_usize_83d6::empty((*ThreadIsolation_trusted_data_.p()).jit_pages_),
            V8_Fatal,
            c"trusted_data_.jit_pages_->empty()"
        );
        Self::Delete_3cbf((*ThreadIsolation_trusted_data_.p()).jit_pages_);
        rt::check!(
            !(*ThreadIsolation_trusted_data_.p()).jit_pages_mutex_.is_null(),
            V8_Fatal,
            c"(trusted_data_.jit_pages_mutex_) != nullptr"
        );
        Self::Delete_Mutex((*ThreadIsolation_trusted_data_.p()).jit_pages_mutex_);
    }

    pub unsafe fn LookupJitPageLocked(ret: *mut ThreadIsolation_JitPageReference, addr: usize, size: usize) {
        rt::local!(jit_page, __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>);
        Self::TryLookupJitPageLocked(jit_page, addr, size);
        let _jit_page = rt::guard(jit_page);
        rt::check!(
            __optional_storage_base_JitPageReference::__Cr_has_value_const_c7ad7(
                &raw const (*jit_page).base.base.base.base.base
            ),
            V8_Fatal,
            c"jit_page.has_value()"
        );
        *ret = ThreadIsolation_JitPageReference::new(__Cr_optional_695cf::<
            ThreadIsolation_JitPageReference,
            __optional_move_base_JitPageReference_0,
        >::__Cr_value_cdb01(jit_page));
    }

    /// Lookup a JitPage that spans a given range. Note that JitPages are not
    /// required to align with OS pages. There are no minimum size requirements and
    /// we can split and merge them under the hood for performance optimizations.
    /// IOW, the returned JitPage is guaranteed to span the given range, but
    /// doesn't need to be the exact previously registered JitPage.
    pub unsafe fn LookupJitPage(ret: *mut ThreadIsolation_JitPageReference, addr: usize, size: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*ThreadIsolation_trusted_data_.p()).jit_pages_mutex_));
        Self::LookupJitPageLocked(ret, addr, size);
    }

    /// Unlock a larger region. This allowsV us to lookup allocations in this
    /// region more quickly without switching the write permissions all the time.
    pub unsafe fn LookupWritableJitPage(ret: *mut WritableJitPage, addr: usize, size: usize) {
        WritableJitPage::ctor(ret, addr, size);
    }

    pub unsafe fn TryLookupJitPage(
        ret: *mut __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>,
        addr: usize,
        size: usize,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*ThreadIsolation_trusted_data_.p()).jit_pages_mutex_));
        Self::TryLookupJitPageLocked(ret, addr, size);
    }

    pub unsafe fn TryLookupJitPageWithoutBlocking(
        ret: *mut __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>,
        addr: usize,
    ) {
        // Try to lock the pages mutex and the mutex of the page itself to prevent
        // potential deadlocks. The profiler can try to do a lookup from a signal
        // handler. If that signal handler runs while the thread locked one of these
        // mutexes, it would result in a deadlock.
        let mut guard = rt::room!(optional_MutexGuard);
        LockGuard::<Mutex>::TryLock(&raw mut guard, (*ThreadIsolation_trusted_data_.p()).jit_pages_mutex_);
        let _guard = rt::guard(&raw mut guard);
        if !optional_MutexGuard::__Cr_to_bool_const_a5a8d(&raw const guard) {
            *ret = __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_new_5e35f();
            return;
        }
        // upper_bound gives us an iterator to the position after address.
        let mut it = map_usize_83d6::__Cr_upper_bound_usize_ref_f7695(
            (*ThreadIsolation_trusted_data_.p()).jit_pages_,
            &raw const addr,
        );
        // The previous page should be the one we're looking for.
        if __Cr_op_eq_T_T_414b9::<usize, *mut ThreadIsolation_JitPage, __tree_node_93b1>(
            it,
            map_usize_83d6::begin::<__tree_node_93b1>((*ThreadIsolation_trusted_data_.p()).jit_pages_),
        ) {
            *ret = __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_new_5e35f();
            return;
        }
        __map_iterator::<__tree_iterator_1fab>::op_post_dec(&raw mut it, 0);
        rt::local!(jit_page, __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>);
        ThreadIsolation_JitPageReference::TryLock(
            jit_page,
            (*__map_iterator::<__tree_iterator_1fab>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            (*__map_iterator::<__tree_iterator_1fab>::__Cr_op_arrow_const_f7497(&raw const it)).first,
        );
        let _jit_page = rt::guard(jit_page);
        if !__Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_to_bool_const_a5a8d(jit_page) {
            *ret = __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_new_5e35f();
            return;
        }
        // If the address is not in the range of the jit page, return.
        if ThreadIsolation_JitPageReference::End(__Cr_optional_695cf::<
            ThreadIsolation_JitPageReference,
            __optional_move_base_JitPageReference_0,
        >::__Cr_op_arrow_85e75(jit_page))
            <= addr
        {
            *ret = __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_new_5e35f();
            return;
        }
        __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::ctor_optional_JitPageReference_ref(ret, jit_page);
    }

    /// The caller needs to hold a lock of the jit_pages_mutex_
    pub unsafe fn TryLookupJitPageLocked(
        ret: *mut __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>,
        addr: usize,
        size: usize,
    ) {
        let end = addr.wrapping_add(size);
        let _cmp = CmpGTImpl_usize_usize(end, addr);
        rt::check!(_cmp, V8_Fatal, c"end > addr");
        // upper_bound gives us an iterator to the position after address.
        let mut it = map_usize_83d6::__Cr_upper_bound_usize_ref_f7695(
            (*ThreadIsolation_trusted_data_.p()).jit_pages_,
            &raw const addr,
        );
        // The previous page should be the one we're looking for.
        if __Cr_op_eq_T_T_414b9::<usize, *mut ThreadIsolation_JitPage, __tree_node_93b1>(
            it,
            map_usize_83d6::begin::<__tree_node_93b1>((*ThreadIsolation_trusted_data_.p()).jit_pages_),
        ) {
            *ret = __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_new_5e35f();
            return;
        }
        __map_iterator::<__tree_iterator_1fab>::op_post_dec(&raw mut it, 0);
        rt::local!(jit_page, ThreadIsolation_JitPageReference);
        ThreadIsolation_JitPageReference::ctor(
            jit_page,
            (*__map_iterator::<__tree_iterator_1fab>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            (*__map_iterator::<__tree_iterator_1fab>::__Cr_op_arrow_const_f7497(&raw const it)).first,
        );
        let _jit_page = rt::guard(jit_page);
        // If the address is not in the range of the jit page, return.
        if ThreadIsolation_JitPageReference::End(jit_page) <= addr {
            *ret = __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_new_5e35f();
            return;
        }
        if ThreadIsolation_JitPageReference::End(jit_page) >= end {
            *ret = __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::new_JitPageReference_0(jit_page);
            return;
        }
        // It's possible that the allocation spans multiple pages, merge them.
        let to_delete_start = *__map_iterator::<__tree_iterator_1fab>::op_inc(&raw mut it);
        while ThreadIsolation_JitPageReference::End(jit_page) < end
            && __Cr_op_ne_T_T_c0603::<usize, *mut ThreadIsolation_JitPage, __tree_node_93b1>(
                it,
                map_usize_83d6::end::<__tree_node_93b1>((*ThreadIsolation_trusted_data_.p()).jit_pages_),
            )
        {
            {
                rt::local!(next_page, ThreadIsolation_JitPageReference);
                ThreadIsolation_JitPageReference::ctor(
                    next_page,
                    (*__map_iterator::<__tree_iterator_1fab>::__Cr_op_arrow_const_f7497(&raw const it)).second,
                    (*__map_iterator::<__tree_iterator_1fab>::__Cr_op_arrow_const_f7497(&raw const it)).first,
                );
                let _next_page = rt::guard(next_page);
                let _cmp = CmpEQImpl_usize_usize(
                    ThreadIsolation_JitPageReference::Address(next_page),
                    ThreadIsolation_JitPageReference::End(jit_page),
                );
                rt::check!(_cmp, V8_Fatal, c"next_page.Address() == jit_page.End()");
                ThreadIsolation_JitPageReference::Merge(jit_page, next_page);
            }
            Self::Delete_JitPage(
                (*__map_iterator::<__tree_iterator_1fab>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            );
            __map_iterator::<__tree_iterator_1fab>::op_post_inc(&raw mut it, 0);
        }
        map_usize_83d6::erase_T_T(
            (*ThreadIsolation_trusted_data_.p()).jit_pages_,
            __map_const_iterator::<__tree_const_iterator_0dae>::__Cr_new_T_d1179(to_delete_start),
            __map_const_iterator::<__tree_const_iterator_0dae>::__Cr_new_T_d1179(it),
        );
        if ThreadIsolation_JitPageReference::End(jit_page) < end {
            *ret = __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_new_5e35f();
            return;
        }
        *ret = __Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::new_JitPageReference_0(jit_page);
    }
}

pub unsafe fn GetSize(jit_page: *mut ThreadIsolation_JitPage) -> usize {
    rt::temp!(t_1, ThreadIsolation_JitPageReference);
    ThreadIsolation_JitPageReference::ctor(t_1.p(), jit_page, 0);
    ThreadIsolation_JitPageReference::Size(t_1.live())
}

pub unsafe fn GetSize_JitAllocation(allocation: ThreadIsolation_JitAllocation) -> usize { allocation.Size() }

pub unsafe fn CheckForRegionOverlap_5ea8(map: *const map_usize_eb65, addr: usize, size: usize) {
    // The data is untrusted from the pov of CFI, so we check that there's no
    // overlaps with existing regions etc.
    let _cmp = CmpGEImpl_usize_usize(addr.wrapping_add(size), addr);
    rt::check!(_cmp, V8_Fatal, c"addr + size >= addr");
    // Find an entry in the map with key > addr
    let mut it = map_usize_eb65::__Cr_upper_bound_usize_ref_const_3674f(map, &raw const addr);
    let is_begin = __Cr_op_eq_T_T_70eaf::<usize, ThreadIsolation_JitAllocation, __tree_node_8e5b>(
        it,
        map_usize_eb65::begin_const::<__tree_node_8e5b>(map),
    );
    let is_end = __Cr_op_eq_T_T_70eaf::<usize, ThreadIsolation_JitAllocation, __tree_node_8e5b>(
        it,
        map_usize_eb65::end_const::<__tree_node_8e5b>(map),
    );
    // Check for overlap with the next entry
    if !is_end {
        let next_addr =
            (*__map_const_iterator::<__tree_const_iterator_7fff>::__Cr_op_arrow_const_d574b(&raw const it)).first;
        let offset = next_addr.wrapping_sub(addr);
        let _cmp = CmpLEImpl_usize_usize(size, offset);
        rt::check!(_cmp, V8_Fatal, c"size <= offset");
    }
    // Check the previous entry for overlap
    if !is_begin {
        __map_const_iterator::<__tree_const_iterator_7fff>::op_post_dec(&raw mut it, 0);
        let prev_addr =
            (*__map_const_iterator::<__tree_const_iterator_7fff>::__Cr_op_arrow_const_d574b(&raw const it)).first;
        let prev_entry =
            &raw const (*__map_const_iterator::<__tree_const_iterator_7fff>::__Cr_op_arrow_const_d574b(&raw const it))
                .second;
        let offset = addr.wrapping_sub(prev_addr);
        let _cmp = CmpLEImpl_usize_usize(GetSize_JitAllocation(*prev_entry), offset);
        rt::check!(_cmp, V8_Fatal, c"GetSize(prev_entry) <= offset");
    }
}

pub unsafe fn CheckForRegionOverlap_f90c(map: *const map_usize_83d6, addr: usize, size: usize) {
    // The data is untrusted from the pov of CFI, so we check that there's no
    // overlaps with existing regions etc.
    let _cmp = CmpGEImpl_usize_usize(addr.wrapping_add(size), addr);
    rt::check!(_cmp, V8_Fatal, c"addr + size >= addr");
    // Find an entry in the map with key > addr
    let mut it = map_usize_83d6::__Cr_upper_bound_usize_ref_const_e38b1(map, &raw const addr);
    let is_begin = __Cr_op_eq_T_T_70eaf::<usize, *mut ThreadIsolation_JitPage, __tree_node_93b1>(
        it,
        map_usize_83d6::begin_const::<__tree_node_93b1>(map),
    );
    let is_end = __Cr_op_eq_T_T_70eaf::<usize, *mut ThreadIsolation_JitPage, __tree_node_93b1>(
        it,
        map_usize_83d6::end_const::<__tree_node_93b1>(map),
    );
    // Check for overlap with the next entry
    if !is_end {
        let next_addr =
            (*__map_const_iterator::<__tree_const_iterator_0dae>::__Cr_op_arrow_const_d574b(&raw const it)).first;
        let offset = next_addr.wrapping_sub(addr);
        let _cmp = CmpLEImpl_usize_usize(size, offset);
        rt::check!(_cmp, V8_Fatal, c"size <= offset");
    }
    // Check the previous entry for overlap
    if !is_begin {
        __map_const_iterator::<__tree_const_iterator_0dae>::op_post_dec(&raw mut it, 0);
        let prev_addr =
            (*__map_const_iterator::<__tree_const_iterator_0dae>::__Cr_op_arrow_const_d574b(&raw const it)).first;
        let prev_entry =
            &raw const (*__map_const_iterator::<__tree_const_iterator_0dae>::__Cr_op_arrow_const_d574b(&raw const it))
                .second;
        let offset = addr.wrapping_sub(prev_addr);
        let _cmp = CmpLEImpl_usize_usize(GetSize(*prev_entry), offset);
        rt::check!(_cmp, V8_Fatal, c"GetSize(prev_entry) <= offset");
    }
}

pub unsafe fn AllocationIsBehindRange_3c8d(
    range_start: usize,
    range_size: usize,
    it: *const __map_iterator<__tree_iterator_a99e>,
) -> bool {
    let range_end = range_start.wrapping_add(range_size);
    let allocation_start = (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(it)).first;
    let allocation_size = (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(it)).second.Size();
    let allocation_end = allocation_start.wrapping_add(allocation_size);
    if allocation_start >= range_end {
        return true;
    }
    let _cmp = CmpLEImpl_usize_usize(allocation_end, range_end);
    rt::check!(_cmp, V8_Fatal, c"allocation_end <= range_end");
    false
}

impl ThreadIsolation_JitPageReference {
    pub unsafe fn ctor(this: *mut Self, jit_page: *mut ThreadIsolation_JitPage, address: usize) {
        (*this).page_lock_ = LockGuard::<Mutex>::new(&raw mut (*jit_page).mutex_);
        (*this).jit_page_ = jit_page;
        (*this).address_ = address;
    }

    pub unsafe fn ctor_MutexGuard_ref(
        this: *mut Self,
        page_lock: *mut LockGuard<Mutex>,
        jit_page: *mut ThreadIsolation_JitPage,
        address: usize,
    ) {
        (*this).page_lock_ = LockGuard::<Mutex>::new_MutexGuard_ref(page_lock);
        (*this).jit_page_ = jit_page;
        (*this).address_ = address;
    }

    pub unsafe fn TryLock(
        ret: *mut __Cr_optional_695cf<Self, __optional_move_base_JitPageReference_0>,
        jit_page: *mut ThreadIsolation_JitPage,
        address: usize,
    ) {
        let mut page_lock = rt::room!(optional_MutexGuard);
        LockGuard::<Mutex>::TryLock(&raw mut page_lock, &raw mut (*jit_page).mutex_);
        let _page_lock = rt::guard(&raw mut page_lock);
        if !optional_MutexGuard::__Cr_to_bool_const_a5a8d(&raw const page_lock) {
            *ret = __Cr_optional_695cf::<Self, __optional_move_base_JitPageReference_0>::__Cr_new_5e35f();
            return;
        }
        *ret = {
            rt::temp!(t_1, Self);
            Self::ctor_MutexGuard_ref(
                t_1.p(),
                optional_MutexGuard::__Cr_op_deref_6c06b(&raw mut page_lock),
                jit_page,
                address,
            );
            __Cr_optional_695cf::<Self, __optional_move_base_JitPageReference_0>::new_JitPageReference_0(t_1.live())
        };
    }
}

impl ThreadIsolation_JitPage {
    pub unsafe fn dtor(this: *mut Self) {
        map_usize_eb65::__Cr_dtor_2dc5f(&raw mut (*this).allocations_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }
}

impl ThreadIsolation_JitPageReference {
    pub unsafe fn Size(this: *const Self) -> usize { (*(*this).jit_page_).size_ }

    pub unsafe fn Shrink(this: *mut Self, tail: *mut ThreadIsolation_JitPage) {
        (*(*this).jit_page_).size_ = (*(*this).jit_page_).size_.wrapping_sub((*tail).size_);
        // Move all allocations that are out of bounds.
        let it = map_usize_eb65::lower_bound_usize_ref(&raw mut (*(*this).jit_page_).allocations_, &Self::End(this));
        map_usize_eb65::insert_5b84(
            &raw mut (*tail).allocations_,
            it,
            map_usize_eb65::end::<__tree_node_8e5b>(&raw mut (*(*this).jit_page_).allocations_),
        );
        map_usize_eb65::erase_T_T(
            &raw mut (*(*this).jit_page_).allocations_,
            __map_const_iterator::<__tree_const_iterator_7fff>::__Cr_new_T_d1179(it),
            __map_const_iterator::<__tree_const_iterator_7fff>::__Cr_new_T_d1179(
                map_usize_eb65::end::<__tree_node_8e5b>(&raw mut (*(*this).jit_page_).allocations_),
            ),
        );
    }

    pub unsafe fn Expand(this: *mut Self, offset: usize) {
        (*(*this).jit_page_).size_ = (*(*this).jit_page_).size_.wrapping_add(offset);
    }

    pub unsafe fn Merge(this: *mut Self, next: *mut Self) {
        (*(*this).jit_page_).size_ = (*(*this).jit_page_).size_.wrapping_add((*(*next).jit_page_).size_);
        (*(*next).jit_page_).size_ = 0;
        map_usize_eb65::merge_less_usize(
            &raw mut (*(*this).jit_page_).allocations_,
            &raw mut (*(*next).jit_page_).allocations_,
        );
    }

    pub unsafe fn RegisterAllocation(
        this: *mut Self,
        mut addr: usize,
        size: usize,
        type_: ThreadIsolation_JitAllocationType,
    ) -> *mut ThreadIsolation_JitAllocation {
        // The data is untrusted from the pov of CFI, so the checks are security
        // sensitive.
        let _cmp = CmpGEImpl_usize_usize(addr, (*this).address_);
        rt::check!(_cmp, V8_Fatal, c"addr >= address_");
        let offset = addr.wrapping_sub((*this).address_);
        let end_offset = offset.wrapping_add(size);
        let _cmp = CmpGTImpl_usize_usize(end_offset, offset);
        rt::check!(_cmp, V8_Fatal, c"end_offset > offset");
        let _cmp = CmpGTImpl_usize_usize((*(*this).jit_page_).size_, offset);
        rt::check!(_cmp, V8_Fatal, c"jit_page_->size_ > offset");
        let _cmp = CmpGEImpl_usize_usize((*(*this).jit_page_).size_, end_offset);
        rt::check!(_cmp, V8_Fatal, c"jit_page_->size_ >= end_offset");
        CheckForRegionOverlap_5ea8(&raw const (*(*this).jit_page_).allocations_, addr, size);
        &raw mut (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(
            &map_usize_eb65::emplace_usize_ref_JitAllocation(
                &raw mut (*(*this).jit_page_).allocations_,
                &raw mut addr,
                &mut ThreadIsolation_JitAllocation::new(size, type_),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn LookupAllocation(
        this: *mut Self,
        addr: usize,
        size: usize,
        type_: ThreadIsolation_JitAllocationType,
    ) -> *mut ThreadIsolation_JitAllocation {
        let it = map_usize_eb65::__Cr_find_usize_ref_f3cc7(&raw mut (*(*this).jit_page_).allocations_, &raw const addr);
        let _cmp =
            CmpNEImpl_9327(it, map_usize_eb65::end::<__tree_node_8e5b>(&raw mut (*(*this).jit_page_).allocations_));
        rt::check!(_cmp, V8_Fatal, c"it != jit_page_->allocations_.end()");
        let _cmp = CmpEQImpl_usize_usize(
            (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).second.Size(),
            size,
        );
        rt::check!(_cmp, V8_Fatal, c"it->second.Size() == size");
        let _cmp = base_CmpEQImpl_T_T_424_a50cb(
            (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).second.Type(),
            type_,
        );
        rt::check!(_cmp, V8_Fatal, c"it->second.Type() == type");
        &raw mut (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    pub unsafe fn Contains(
        this: *const Self,
        addr: usize,
        size: usize,
        type_: ThreadIsolation_JitAllocationType,
    ) -> bool {
        let it = map_usize_eb65::__Cr_find_usize_ref_f3cc7(&raw mut (*(*this).jit_page_).allocations_, &raw const addr);
        __Cr_op_ne_T_T_c0603::<usize, ThreadIsolation_JitAllocation, __tree_node_8e5b>(
            it,
            map_usize_eb65::end::<__tree_node_8e5b>(&raw mut (*(*this).jit_page_).allocations_),
        ) && (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).second.Size() == size
            && (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).second.Type()
                == type_
    }

    pub unsafe fn UnregisterAllocation(this: *mut Self, addr: usize) {
        // TODO(sroettger): check that the memory is not in use (scan shadow stacks).
        let _cmp = CmpEQImpl_usize_i32(
            map_usize_eb65::__Cr_erase_usize_ref_fadcc(&raw mut (*(*this).jit_page_).allocations_, &raw const addr),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"jit_page_->allocations_.erase(addr) == 1");
    }

    pub unsafe fn UnregisterRange(this: *mut Self, start: usize, size: usize) {
        let begin = map_usize_eb65::lower_bound_usize_ref(&raw mut (*(*this).jit_page_).allocations_, &raw const start);
        let mut end = begin;
        while __Cr_op_ne_T_T_c0603::<usize, ThreadIsolation_JitAllocation, __tree_node_8e5b>(
            end,
            map_usize_eb65::end::<__tree_node_8e5b>(&raw mut (*(*this).jit_page_).allocations_),
        ) && !AllocationIsBehindRange_3c8d(start, size, &raw const end)
        {
            __map_iterator::<__tree_iterator_a99e>::op_post_inc(&raw mut end, 0);
        }
        // TODO(sroettger): check that the memory is not in use (scan shadow stacks).
        map_usize_eb65::erase_T_T(
            &raw mut (*(*this).jit_page_).allocations_,
            __map_const_iterator::<__tree_const_iterator_7fff>::__Cr_new_T_d1179(begin),
            __map_const_iterator::<__tree_const_iterator_7fff>::__Cr_new_T_d1179(end),
        );
    }

    pub unsafe fn UnregisterAllocationsExcept(
        this: *mut Self,
        start: usize,
        size: usize,
        keep: *const vector_ElementOfImplCorpusType,
    ) {
        // TODO(sroettger): check that the page is not in use (scan shadow stacks).
        rt::local!(keep_allocations, map_usize_eb65);
        map_usize_eb65::ctor(keep_allocations);
        let _keep_allocations = rt::guard(keep_allocations);
        let mut keep_before =
            map_usize_eb65::lower_bound_usize_ref(&raw mut (*(*this).jit_page_).allocations_, &raw const start);
        let keep_after = map_usize_eb65::lower_bound_usize_ref(
            &raw mut (*(*this).jit_page_).allocations_,
            &start.wrapping_add(size),
        );
        // keep all allocations before the start address.
        if __Cr_op_ne_T_T_c0603::<usize, ThreadIsolation_JitAllocation, __tree_node_8e5b>(
            keep_before,
            map_usize_eb65::begin::<__tree_node_8e5b>(&raw mut (*(*this).jit_page_).allocations_),
        ) {
            __map_iterator::<__tree_iterator_a99e>::op_post_dec(&raw mut keep_before, 0);
            map_usize_eb65::insert_5b84(
                keep_allocations,
                map_usize_eb65::begin::<__tree_node_8e5b>(&raw mut (*(*this).jit_page_).allocations_),
                keep_before,
            );
        }
        // from the start address, keep only allocations passed in the vector
        let mut keep_iterator = vector_ElementOfImplCorpusType::begin_const(keep);
        let mut it = keep_before;
        while __Cr_op_ne_T_T_c0603::<usize, ThreadIsolation_JitAllocation, __tree_node_8e5b>(it, keep_after) {
            if __Cr_op_eq_T_T_1f82b::<usize>(keep_iterator, vector_ElementOfImplCorpusType::end_const(keep)) {
                break;
            }
            if (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).first
                == *keep_iterator.op_deref()
            {
                map_usize_eb65::emplace_hint_usize_ref_JitAllocation_ref(
                    keep_allocations,
                    __map_const_iterator::<__tree_const_iterator_7fff>::__Cr_new_T_d1179(map_usize_eb65::end::<
                        __tree_node_8e5b,
                    >(
                        keep_allocations
                    )),
                    &raw const (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it))
                        .first,
                    &raw mut (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).second,
                );
                __wrap_iter::<*const usize>::__Cr_op_post_inc_i32_051b7(&raw mut keep_iterator, 0);
            }
            __map_iterator::<__tree_iterator_a99e>::op_post_inc(&raw mut it, 0);
        }
        let _cmp = CmpEQImpl_3d85(keep_iterator, vector_ElementOfImplCorpusType::end_const(keep));
        rt::check!(_cmp, V8_Fatal, c"keep_iterator == keep.end()");
        // keep all allocations after the region
        map_usize_eb65::insert_5b84(
            keep_allocations,
            keep_after,
            map_usize_eb65::end::<__tree_node_8e5b>(&raw mut (*(*this).jit_page_).allocations_),
        );
        map_usize_eb65::swap(&raw mut (*(*this).jit_page_).allocations_, keep_allocations);
    }

    pub unsafe fn StartOfAllocationAt(
        this: *mut Self,
        inner_pointer: usize,
        type_: ThreadIsolation_JitAllocationType,
    ) -> __Cr_optional_15d95<usize> {
        let mut it = map_usize_eb65::__Cr_upper_bound_usize_ref_b5175(
            &raw mut (*(*this).jit_page_).allocations_,
            &raw const inner_pointer,
        );
        if __Cr_op_eq_T_T_414b9::<usize, ThreadIsolation_JitAllocation, __tree_node_8e5b>(
            it,
            map_usize_eb65::begin::<__tree_node_8e5b>(&raw mut (*(*this).jit_page_).allocations_),
        ) {
            return __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        }
        __map_iterator::<__tree_iterator_a99e>::op_post_dec(&raw mut it, 0);
        let offset = inner_pointer
            .wrapping_sub((*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).first);
        if (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).second.Size() <= offset
            || (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).second.Type()
                != type_
        {
            return __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        }
        __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(
            (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).first,
        )
    }

    pub unsafe fn AllocationContaining(
        this: *mut Self,
        inner_pointer: usize,
    ) -> pair<usize, *mut ThreadIsolation_JitAllocation> {
        let mut it = map_usize_eb65::__Cr_upper_bound_usize_ref_b5175(
            &raw mut (*(*this).jit_page_).allocations_,
            &raw const inner_pointer,
        );
        let _cmp =
            CmpNEImpl_9327(it, map_usize_eb65::begin::<__tree_node_8e5b>(&raw mut (*(*this).jit_page_).allocations_));
        rt::check!(_cmp, V8_Fatal, c"it != jit_page_->allocations_.begin()");
        __map_iterator::<__tree_iterator_a99e>::op_post_dec(&raw mut it, 0);
        let offset = inner_pointer
            .wrapping_sub((*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).first);
        let _cmp = CmpGTImpl_usize_usize(
            (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).second.Size(),
            offset,
        );
        rt::check!(_cmp, V8_Fatal, c"it->second.Size() > offset");
        pair::<usize, *mut ThreadIsolation_JitAllocation>::__Cr_new_T_T_141_d5787(
            (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).first,
            &raw mut (*__map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const it)).second,
        )
    }

    pub unsafe fn EndOfLastAllocation(this: *mut Self) -> usize {
        if map_usize_eb65::empty(&raw const (*(*this).jit_page_).allocations_) {
            return (*this).address_;
        }
        let last = map_usize_eb65::rbegin(&raw mut (*(*this).jit_page_).allocations_);
        (*last.__Cr_op_arrow_const_0c0de()).first.wrapping_add((*last.__Cr_op_arrow_const_0c0de()).second.Size())
    }
}

impl ThreadIsolation {
    /// Register a new JIT region.
    pub unsafe fn RegisterJitPage(mut address: usize, mut size: usize) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Adding new executable memory.".as_ptr()));
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*ThreadIsolation_trusted_data_.p()).jit_pages_mutex_));
        CheckForRegionOverlap_f90c((*ThreadIsolation_trusted_data_.p()).jit_pages_, address, size);
        let mut jit_page = std::ptr::null_mut::<ThreadIsolation_JitPage>();
        Self::ConstructNew_JitPage_usize_ref(&raw mut jit_page, &raw mut size);
        map_usize_83d6::emplace_usize_ref::<*mut usize>(
            (*ThreadIsolation_trusted_data_.p()).jit_pages_,
            &raw mut address,
            &raw mut jit_page,
        );
    }

    /// Unregister a JIT region that is about to be unmpapped.
    pub unsafe fn UnregisterJitPage(address: usize, mut size: usize) {
        // TODO(sroettger): merge the write scopes higher up.
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Removing executable memory.".as_ptr()));
        let to_delete: *mut ThreadIsolation_JitPage;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new((*ThreadIsolation_trusted_data_.p()).jit_pages_mutex_));
            rt::local!(jit_page, ThreadIsolation_JitPageReference);
            Self::LookupJitPageLocked(jit_page, address, size);
            let _jit_page = rt::guard(jit_page);
            // We're merging jit pages together, so potentially split them back up
            // if we're only freeing a subrange.

            let mut to_free_end = address.wrapping_add(size);
            let jit_page_end = ThreadIsolation_JitPageReference::Address(jit_page)
                .wrapping_add(ThreadIsolation_JitPageReference::Size(jit_page));
            if to_free_end < jit_page_end {
                // There's a tail after the page that we release. Shrink the page and
                // add the tail to the map.
                let mut tail_size = jit_page_end.wrapping_sub(to_free_end);
                let mut tail = std::ptr::null_mut::<ThreadIsolation_JitPage>();
                Self::ConstructNew_JitPage_usize_ref(&raw mut tail, &raw mut tail_size);
                ThreadIsolation_JitPageReference::Shrink(jit_page, tail);
                map_usize_83d6::emplace_usize_ref::<*mut usize>(
                    (*ThreadIsolation_trusted_data_.p()).jit_pages_,
                    &raw mut to_free_end,
                    &raw mut tail,
                );
            }
            if address == ThreadIsolation_JitPageReference::Address(jit_page) {
                // We remove the start of the region, just remove it from the map.
                to_delete = ThreadIsolation_JitPageReference::JitPage(jit_page);
                map_usize_83d6::__Cr_erase_usize_ref_655b6(
                    (*ThreadIsolation_trusted_data_.p()).jit_pages_,
                    &raw const address,
                );
            } else {
                // Otherwise, we need to shrink the region.
                let mut tail = std::ptr::null_mut::<ThreadIsolation_JitPage>();
                Self::ConstructNew_JitPage_usize_ref(&raw mut tail, &raw mut size);
                ThreadIsolation_JitPageReference::Shrink(jit_page, tail);
                to_delete = tail;
            }
        }
        Self::Delete_JitPage(to_delete);
    }

    /// Make a page executable. Needs to be registered first. Should only be called
    /// if Enabled() is true.
    pub unsafe fn MakeExecutable(address: usize, size: usize) -> bool {
        // TODO(sroettger): ensure that this can only happen at prcoess startup.

        MemoryProtectionKey::SetPermissionsAndKey(
            AddressRegion::new_usize(address, size),
            page_permissions::kReadWriteExecute,
            Self::pkey(),
        )
    }

    /// Register a new JIT allocation for tracking and return a writable reference
    /// to it. All writes should go through the returned WritableJitAllocation
    /// object since it will perform additional validation required for CFI.
    pub unsafe fn RegisterJitAllocation(
        ret: *mut WritableJitAllocation,
        obj: usize,
        size: usize,
        type_: ThreadIsolation_JitAllocationType,
        enforce_write_api: bool,
    ) {
        WritableJitAllocation::ctor(
            ret,
            obj,
            size,
            type_,
            writable_jit_allocation_jit_allocation_source::kRegister,
            enforce_write_api,
        );
    }

    /// TODO(sroettger): remove this overwrite and use RegisterJitAllocation
    /// instead.
    pub unsafe fn RegisterInstructionStreamAllocation(
        ret: *mut WritableJitAllocation,
        addr: usize,
        size: usize,
        enforce_write_api: bool,
    ) {
        Self::RegisterJitAllocation(
            ret,
            addr,
            size,
            thread_isolation_jit_allocation_type::kInstructionStream,
            enforce_write_api,
        );
    }

    /// Get writable reference to a previously registered allocation. All writes to
    /// executable memory need to go through one of these Writable* objects since
    /// this is where we perform CFI validation.
    /// If enforce_write_api is set, all writes to JIT memory need to go through
    /// this object.
    pub unsafe fn LookupJitAllocation(
        ret: *mut WritableJitAllocation,
        addr: usize,
        size: usize,
        type_: ThreadIsolation_JitAllocationType,
        enforce_write_api: bool,
    ) {
        WritableJitAllocation::ctor(
            ret,
            addr,
            size,
            type_,
            writable_jit_allocation_jit_allocation_source::kLookup,
            enforce_write_api,
        );
    }

    /// Register multiple consecutive allocations together.
    pub unsafe fn RegisterJitAllocations(
        mut start: usize,
        sizes: *const vector_ElementOfImplCorpusType,
        type_: ThreadIsolation_JitAllocationType,
    ) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Register bulk allocations.".as_ptr()));
        let mut total_size: usize = 0;
        for size in rt::values(
            vector_ElementOfImplCorpusType::begin_const(sizes).__i_,
            vector_ElementOfImplCorpusType::end_const(sizes).__i_,
        ) {
            total_size = total_size.wrapping_add(size);
        }
        let kSplitThreshold: usize = 0x40000;
        let mut page_ref = rt::room!(ThreadIsolation_JitPageReference);
        if total_size >= kSplitThreshold {
            Self::SplitJitPage(&raw mut page_ref, start, total_size);
        } else {
            Self::LookupJitPage(&raw mut page_ref, start, total_size);
        }
        let _page_ref = rt::guard(&raw mut page_ref);
        for size in rt::values(
            vector_ElementOfImplCorpusType::begin_const(sizes).__i_,
            vector_ElementOfImplCorpusType::end_const(sizes).__i_,
        ) {
            ThreadIsolation_JitPageReference::RegisterAllocation(&raw mut page_ref, start, size, type_);
            start = start.wrapping_add(size);
        }
    }

    pub unsafe fn RegisterJitAllocationForTesting(obj: usize, size: usize, type_: ThreadIsolation_JitAllocationType) {
        {
            rt::temp!(t_1, WritableJitAllocation);
            Self::RegisterJitAllocation(t_1.p(), obj, size, type_, false);
            t_1.live();
        }
    }

    pub unsafe fn UnregisterJitAllocationForTesting(addr: usize, size: usize) {
        {
            rt::temp!(t_1, ThreadIsolation_JitPageReference);
            Self::LookupJitPage(t_1.p(), addr, size);
            ThreadIsolation_JitPageReference::UnregisterAllocation(t_1.live(), addr);
        }
    }

    pub unsafe fn UnregisterWasmAllocation(addr: usize, size: usize) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"UnregisterWasmAllocation".as_ptr()));
        {
            rt::temp!(t_1, ThreadIsolation_JitPageReference);
            Self::LookupJitPage(t_1.p(), addr, size);
            ThreadIsolation_JitPageReference::UnregisterAllocation(t_1.live(), addr);
        }
    }

    pub unsafe fn SplitJitPage(ret: *mut ThreadIsolation_JitPageReference, addr: usize, size: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*ThreadIsolation_trusted_data_.p()).jit_pages_mutex_));
        Self::SplitJitPageLocked(ret, addr, size);
    }

    pub unsafe fn SplitJitPageLocked(ret: *mut ThreadIsolation_JitPageReference, mut addr: usize, mut size: usize) {
        rt::local!(jit_page, ThreadIsolation_JitPageReference);
        Self::LookupJitPageLocked(jit_page, addr, size);
        let _jit_page = rt::guard(jit_page);
        // Split the JitPage into upto three pages.
        let head_size = addr.wrapping_sub(ThreadIsolation_JitPageReference::Address(jit_page));
        let mut tail_size = ThreadIsolation_JitPageReference::Size(jit_page).wrapping_sub(size).wrapping_sub(head_size);
        if tail_size > 0 {
            let mut tail = std::ptr::null_mut::<ThreadIsolation_JitPage>();
            Self::ConstructNew_JitPage_usize_ref(&raw mut tail, &raw mut tail_size);
            ThreadIsolation_JitPageReference::Shrink(jit_page, tail);
            map_usize_83d6::emplace_usize_ref::<usize>(
                (*ThreadIsolation_trusted_data_.p()).jit_pages_,
                &mut addr.wrapping_add(size),
                &raw mut tail,
            );
        }
        if head_size > 0 {
            let mut mid = std::ptr::null_mut::<ThreadIsolation_JitPage>();
            Self::ConstructNew_JitPage_usize_ref(&raw mut mid, &raw mut size);
            ThreadIsolation_JitPageReference::Shrink(jit_page, mid);
            // Defense in depth: the cut should not be in the middle of a code object.
            rt::check!(
                ThreadIsolation_JitPageReference::EndOfLastAllocation(jit_page)
                    <= ThreadIsolation_JitPageReference::End(jit_page),
                V8_Fatal,
                c"jit_page.EndOfLastAllocation() <= jit_page.End()"
            );
            map_usize_83d6::emplace_usize_ref::<*mut usize>(
                (*ThreadIsolation_trusted_data_.p()).jit_pages_,
                &raw mut addr,
                &raw mut mid,
            );
            ThreadIsolation_JitPageReference::ctor(ret, mid, addr);
            return;
        }
        *ret = ThreadIsolation_JitPageReference::new(jit_page);
    }

    pub unsafe fn SplitJitPages(
        ret: *mut pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>,
        addr1: usize,
        size1: usize,
        addr2: usize,
        size2: usize,
    ) {
        if addr1 > addr2 {
            rt::local!(reversed_pair, pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>);
            Self::SplitJitPages(reversed_pair, addr2, size2, addr1, size1);
            let _reversed_pair = rt::guard(reversed_pair);
            *ret =
                pair::<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>::new_JitPageReference_6bda(
                    &raw mut (*reversed_pair).second,
                    &raw mut (*reversed_pair).first,
                );
            return;
        }
        // Make sure there's no overlap. SplitJitPageLocked will do additional checks
        // that the sizes don't overflow.
        let _cmp = CmpLEImpl_usize_usize(addr1.wrapping_add(size1), addr2);
        rt::check!(_cmp, V8_Fatal, c"addr1 + size1 <= addr2");
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*ThreadIsolation_trusted_data_.p()).jit_pages_mutex_));
        *ret = {
            rt::temp!(t_1, ThreadIsolation_JitPageReference);
            rt::temp!(t_2, ThreadIsolation_JitPageReference);
            Self::SplitJitPageLocked(t_1.p(), addr1, size1);
            pair::<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>::new_JitPageReference_6bda(
                t_1.live(),
                {
                    Self::SplitJitPageLocked(t_2.p(), addr2, size2);
                    t_2.live()
                },
            )
        };
    }

    pub unsafe fn StartOfJitAllocationAt(
        inner_pointer: usize,
        type_: ThreadIsolation_JitAllocationType,
    ) -> __Cr_optional_15d95<usize> {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"StartOfJitAllocationAt".as_ptr()));
        rt::local!(page, __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>);
        Self::TryLookupJitPage(page, inner_pointer, 1);
        let _page = rt::guard(page);
        if !__Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_to_bool_const_a5a8d(page) {
            return __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        }
        ThreadIsolation_JitPageReference::StartOfAllocationAt(__Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_op_arrow_85e75(page), inner_pointer, type_)
    }

    /// Write-protect a given range of memory. Address and size need to be page
    /// aligned.
    pub unsafe fn WriteProtectMemory(addr: usize, size: usize, page_permissions: PageAllocator_Permission) -> bool {
        if !Self::Enabled() {
            return true;
        }
        MemoryProtectionKey::SetPermissionsAndKey(
            AddressRegion::new_usize(addr, size),
            page_permissions::kNoAccess,
            Self::pkey(),
        )
    }

    /// Try to lookup the start of a jit allocation from inside a signal handler,
    /// returning std::nullopt if a required lock is already held.
    pub unsafe fn TryLookupStartOfJitAllocationAt(
        inner_pointer: usize,
        type_: ThreadIsolation_JitAllocationType,
    ) -> __Cr_optional_15d95<usize> {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"TryLookupStartOfJitAllocationAt".as_ptr()));
        rt::local!(page, __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>);
        Self::TryLookupJitPageWithoutBlocking(page, inner_pointer);
        let _page = rt::guard(page);
        if !__Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_to_bool_const_a5a8d(page) {
            return __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        }
        ThreadIsolation_JitPageReference::StartOfAllocationAt(__Cr_optional_695cf::<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>::__Cr_op_arrow_85e75(page), inner_pointer, type_)
    }
}

impl WritableJitAllocation {
    pub unsafe fn ForInstructionStream(
        ret: *mut Self,
        istream: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    ) {
        Self::ctor(
            ret,
            HeapObject::address(istream.op_arrow() as *const HeapObject),
            InstructionStream::Size(istream.op_arrow()) as usize,
            thread_isolation_jit_allocation_type::kInstructionStream,
            writable_jit_allocation_jit_allocation_source::kLookup,
            false,
        );
    }

    pub unsafe fn UpdateWasmCodePointer(this: *mut Self, code_pointer: WasmCodePointer, signature_hash: usize) {
        let mut write_scope =
            rt::room!(__Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>);
        Self::WriteScopeForApiEnforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        WasmCodePointerTable::UpdateEntrypointUnlocked(
            GetProcessWideWasmCodePointerTable(),
            code_pointer,
            (*this).address_,
            signature_hash,
        );
    }
}

impl ThreadIsolation {
    /// A special case of LookupJitAllocation since in Wasm, we sometimes have to
    /// unlock two allocations (jump tables) together.
    pub unsafe fn LookupJumpTableAllocations(
        ret: *mut WritableJumpTablePair,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        WritableJumpTablePair::ctor(
            ret,
            jump_table_address,
            jump_table_size,
            far_jump_table_address,
            far_jump_table_size,
        );
    }
}

impl WritableJumpTablePair {
    pub unsafe fn dtor(this: *mut Self) {
        optional_43c3::__Cr_dtor_fff7e(&raw mut (*this).jump_table_pages_);
        RwxMemoryWriteScope::dtor(&raw mut (*this).write_scope_);
        WritableJitAllocation::dtor(&raw mut (*this).writable_far_jump_table_);
        WritableJitAllocation::dtor(&raw mut (*this).writable_jump_table_);
    }

    pub unsafe fn ctor_ForTestingTag(
        this: *mut Self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
        p5: WritableJumpTablePair_ForTestingTag,
    ) {
        WritableJitAllocation::ForNonExecutableMemory(
            &raw mut (*this).writable_jump_table_,
            jump_table_address,
            jump_table_size,
            thread_isolation_jit_allocation_type::kWasmJumpTable,
        );
        WritableJitAllocation::ForNonExecutableMemory(
            &raw mut (*this).writable_far_jump_table_,
            far_jump_table_address,
            far_jump_table_size,
            thread_isolation_jit_allocation_type::kWasmFarJumpTable,
        );
        _ = RwxMemoryWriteScope::new(c"for testing".as_ptr());
        (*this).jump_table_pages_ = optional_43c3::__Cr_new_5e35f();
    }

    pub unsafe fn ForTesting(
        ret: *mut Self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        Self::ctor_ForTestingTag(
            ret,
            jump_table_address,
            jump_table_size,
            far_jump_table_address,
            far_jump_table_size,
            WritableJumpTablePair_ForTestingTag { _empty: 0 },
        );
    }
}

/// This scope is a wrapper for APRR/MAP_JIT machinery on MacOS on ARM64
/// ("Apple M1"/Apple Silicon) or Intel PKU (aka. memory protection keys)
/// with respective low-level semantics.
///
/// The semantics on MacOS on ARM64 is the following:
/// The scope switches permissions between writable and executable for all the
/// pages allocated with RWX permissions. Only current thread is affected.
/// This achieves "real" W^X and it's fast (see pthread_jit_write_protect_np()
/// for details).
/// By default it is assumed that the state is executable.
/// It's also assumed that the process has the "com.apple.security.cs.allow-jit"
/// entitlement.
///
/// The semantics on Intel with PKU support is the following:
/// When Intel PKU is available, the scope switches the protection key's
/// permission between writable and not writable. The executable permission
/// cannot be retracted with PKU. That is, this "only" achieves write
/// protection, but is similarly thread-local and fast.
///
/// On other platforms the scope is a no-op and thus it's allowed to be used.
///
/// The scope is reentrant and thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RwxMemoryWriteScope {
    pub _empty: u8,
}

impl rt::Destroy for RwxMemoryWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RwxMemoryWriteScope) { RwxMemoryWriteScope::dtor(this) }
}

/// The ThreadIsolation API is used to protect executable memory using per-thread
/// memory permissions and perform validation for any writes into it.
///
/// It keeps metadata about all JIT regions in write-protected memory and will
/// use it to validate that the writes are safe from a CFI perspective.
/// Its tasks are:
/// * track JIT pages and allocations and check for validity
/// * check for dangling pointers on the shadow stack (not implemented)
/// * validate code writes like code creation, relocation, etc. (not implemented)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation {
    pub _empty: u8,
}

pub type ThreadIsolation_JitAllocationType = i32;
pub mod thread_isolation_jit_allocation_type {
    pub const kInstructionStream: i32 = 0;
    pub const kWasmCode: i32 = 1;
    pub const kWasmJumpTable: i32 = 2;
    pub const kWasmFarJumpTable: i32 = 3;
    pub const kWasmLazyCompileTable: i32 = 4;
}

impl ThreadIsolation {
    #[inline]
    pub unsafe fn pkey() -> i32 { (*ThreadIsolation_trusted_data_.p()).pkey_ }

    #[inline]
    pub unsafe fn PkeyIsAvailable() -> bool { (*ThreadIsolation_trusted_data_.p()).pkey_ != -1 }

    #[inline]
    pub unsafe fn initialized() -> bool { (*ThreadIsolation_trusted_data_.p()).initialized_ }
}

/// A std::allocator implementation that wraps the ThreadIsolated allocator.
/// This is needed to create STL containers backed by ThreadIsolated memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_StlAllocator<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation =
    ThreadIsolation_StlAllocator<pair<usize, ThreadIsolation_JitAllocation>>;

pub type ThreadIsolation_StlAllocator_pair_const_usize_JitPage_ptr =
    ThreadIsolation_StlAllocator<pair<usize, *mut ThreadIsolation_JitPage>>;

impl ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation {
    #[inline]
    pub unsafe fn new_097b(p1: ThreadIsolation_StlAllocator<__tree_node_8e5b>) -> Self {
        Self { _empty: 0, _of: std::marker::PhantomData }
    }
}

impl<T: Copy> ThreadIsolation_StlAllocator<__Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>> {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        n: usize,
    ) -> *mut __Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>> {
        if ThreadIsolation::Enabled() {
            let this_1 = ThreadIsolation::allocator();
            DefaultThreadIsolatedAllocator::Allocate(
                this_1 as *mut DefaultThreadIsolatedAllocator,
                n.wrapping_mul(size_of::<__Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>>()),
            ) as *mut __Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>
        } else {
            rt::operator_new(
                n.wrapping_mul(size_of::<__Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>>()),
            ) as *mut __Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>
        }
    }

    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        ptr: *mut __Cr___tree_node_c55ed<__value_type<usize, T>, pair<usize, T>>,
        n: usize,
    ) {
        if ThreadIsolation::Enabled() {
            let this_1 = ThreadIsolation::allocator();
            DefaultThreadIsolatedAllocator::Free(this_1 as *mut DefaultThreadIsolatedAllocator, ptr as *mut rt::c_void);
        } else {
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_JitAllocation {
    pub size_: usize,
    pub type_: ThreadIsolation_JitAllocationType,
}

impl ThreadIsolation_JitAllocation {
    #[inline]
    pub unsafe fn new(size: usize, type_: ThreadIsolation_JitAllocationType) -> Self { Self { size_: size, type_ } }

    #[inline]
    pub unsafe fn Size(self) -> usize { self.size_ }

    #[inline]
    pub unsafe fn Type(self) -> ThreadIsolation_JitAllocationType { self.type_ }
}

/// All accesses to the JitPage go through the JitPageReference class, which
/// will guard it against concurrent access.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_JitPageReference {
    pub page_lock_: LockGuard<Mutex>,
    pub jit_page_: *mut ThreadIsolation_JitPage,
    /// We get the address from the key of the map when we do a JitPage lookup.
    /// We can save some memory by storing it as part of the reference instead.
    pub address_: usize,
}

impl rt::Destroy for ThreadIsolation_JitPageReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadIsolation_JitPageReference) { ThreadIsolation_JitPageReference::dtor(this) }
}

impl ThreadIsolation_JitPageReference {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LockGuard::<Mutex>::base_dtor_4ba6f(&raw mut (*this).page_lock_); }

    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            page_lock_: LockGuard::<Mutex>::new_MutexGuard_ref(&raw mut (*p1).page_lock_),
            jit_page_: (*p1).jit_page_,
            address_: (*p1).address_,
        }
    }

    #[inline]
    pub unsafe fn Address(this: *const Self) -> usize { (*this).address_ }

    #[inline]
    pub unsafe fn End(this: *const Self) -> usize { Self::Address(this).wrapping_add(Self::Size(this)) }

    #[inline]
    pub unsafe fn Empty(this: *const Self) -> bool {
        map_usize_eb65::empty(&raw const (*(*this).jit_page_).allocations_)
    }

    #[inline]
    pub unsafe fn JitPage(this: *mut Self) -> *mut ThreadIsolation_JitPage { (*this).jit_page_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_JitPage {
    pub mutex_: Mutex,
    pub allocations_: map_usize_eb65,
    pub size_: usize,
}

impl ThreadIsolation_JitPage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, size: usize) {
        Mutex::ctor(&raw mut (*this).mutex_);
        map_usize_eb65::ctor(&raw mut (*this).allocations_);
        (*this).size_ = size;
    }
}

impl ThreadIsolation {
    #[inline]
    pub unsafe fn allocator() -> *mut ThreadIsolatedAllocator { (*ThreadIsolation_trusted_data_.p()).allocator_ }
}

/// The TrustedData needs to be page aligned so that we can protect it using
/// per-thread memory permissions (e.g. pkeys on x64).
#[repr(C, align(4096))]
#[derive(Clone, Copy)]
pub struct ThreadIsolation_TrustedData {
    pub allocator_: *mut ThreadIsolatedAllocator,
    pub pkey_: i32,
    pub jit_pages_mutex_: *mut Mutex,
    pub jit_pages_: *mut map_usize_83d6,
    pub initialized_: bool,
}

impl ThreadIsolation_TrustedData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).allocator_ = std::ptr::null_mut::<ThreadIsolatedAllocator>();
        (*this).pkey_ = -1;
        (*this).initialized_ = false;
    }
}

/// A scope class that temporarily makes the JitAllocation writable. All writes
/// to executable memory should go through this object since it adds validation
/// that the writes are safe for CFI.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJitAllocation {
    pub address_: usize,
    /// TODO(sroettger): we can move the memory write scopes into the Write*
    /// functions in debug builds. This would allow us to ensure that all writes
    /// go through this object.
    /// The scope and page reference are optional in case we're creating a
    /// WritableJitAllocation for off-heap memory. See ForNonExecutableMemory
    /// above.
    pub write_scope_: __Cr_optional_695cf<RwxMemoryWriteScope, __optional_move_base_RwxMemoryWriteScope_0>,
    pub page_ref_: __Cr_optional_695cf<ThreadIsolation_JitPageReference, __optional_move_base_JitPageReference_0>,
    pub allocation_: ThreadIsolation_JitAllocation,
    pub enforce_write_api_: bool,
}

impl rt::Destroy for WritableJitAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJitAllocation) { WritableJitAllocation::dtor(this) }
}

impl WritableJitAllocation {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).allocation_.Size() }
}

pub type WritableJitAllocation_JitAllocationSource = i32;
pub mod writable_jit_allocation_jit_allocation_source {
    pub const kRegister: i32 = 0;
    pub const kLookup: i32 = 1;
}

/// Similar to the WritableJitAllocation, all writes to free space should go
/// through this object since it adds validation that the writes are safe for
/// CFI.
/// For convenience, it can also be used for writes to non-executable memory for
/// which it will skip the CFI checks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableFreeSpace {
    pub address_: usize,
    pub size_: i32,
    pub executable_: bool,
}

impl WritableFreeSpace {
    #[inline]
    pub unsafe fn Address(this: *const Self) -> usize { (*this).address_ }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> i32 { (*this).size_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJitPage {
    pub write_scope_: RwxMemoryWriteScope,
    pub page_ref_: ThreadIsolation_JitPageReference,
}

impl rt::Destroy for WritableJitPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJitPage) { WritableJitPage::dtor(this) }
}

impl WritableJitPage {
    #[inline]
    pub unsafe fn Empty(this: *const Self) -> bool {
        ThreadIsolation_JitPageReference::Empty(&raw const (*this).page_ref_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJumpTablePair {
    /// The WritableJitAllocation objects need to come before the write scope since
    /// we rely on the destructors to reset the write permissions in the right
    /// order when enforcing the write API in debug mode.
    pub writable_jump_table_: WritableJitAllocation,
    pub writable_far_jump_table_: WritableJitAllocation,
    pub write_scope_: RwxMemoryWriteScope,
    pub jump_table_pages_: optional_43c3,
}

impl rt::Destroy for WritableJumpTablePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJumpTablePair) { WritableJumpTablePair::dtor(this) }
}

impl WritableJumpTablePair {
    #[inline]
    pub unsafe fn jump_table(this: *mut Self) -> *mut WritableJitAllocation { &raw mut (*this).writable_jump_table_ }

    #[inline]
    pub unsafe fn far_jump_table(this: *mut Self) -> *mut WritableJitAllocation {
        &raw mut (*this).writable_far_jump_table_
    }
}

/// This constructor is only used for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJumpTablePair_ForTestingTag {
    pub _empty: u8,
}

pub unsafe fn op_eq_pair_const_usize_JitAllocation(
    p1: ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation,
    p2: ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation,
) -> bool {
    true
}

/// This class is a no-op version of the RwxMemoryWriteScope class above.
/// It's used as a target type for other scope type definitions when a no-op
/// semantics is required.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NopRwxMemoryWriteScope {
    pub _empty: u8,
}

impl NopRwxMemoryWriteScope {
    #[inline(always)]
    pub unsafe fn new(comment: *const i8) -> Self { Self { _empty: 0 } }
}

/// Same as the RwxMemoryWriteScope but without inlining the code.
/// This is a workaround for component build issue (crbug/1316800), when
/// a thread_local value can't be properly exported.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RwxMemoryWriteScopeForTesting {
    pub _empty: u8,
}

impl rt::Destroy for RwxMemoryWriteScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut RwxMemoryWriteScopeForTesting) { RwxMemoryWriteScopeForTesting::dtor(this) }
}
