// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/isolate-group.cc, src/init/isolate-group.h

use crate::include::v8_internal::{kPtrComprCageBaseAlignment, kPtrComprCageReservationSize};
use crate::include::v8_platform::{
    Allocator, PageAllocator, PageAllocator_vtable, VirtualAddressSpace, VirtualAddressSpace_vtable, page_permissions,
};
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d8969, __atomic_base_Isolate_ptr_0, atomic_i32,
    atomic_u8,
};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__memory::shared_ptr::weak_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_PageAllocator_3c9d7, unique_ptr_CodeRange, unique_ptr_GlobalSafepoint, unique_ptr_MemoryPool,
    unique_ptr_OptimizingCompileTaskExecutor, unique_ptr_ReadOnlyArtifacts,
};
use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{page_freeing_mode, page_initialization_mode};
use crate::src::base::build_config::{kPageSizeBits, kRegularPageSize};
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_2232d, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_ff5e1,
};
use crate::src::base::macros::{RoundDown_usize, RoundUp_usize};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::globals::{kContiguousReadOnlyReservationSize, kMaximalTrustedRangeSize, kSystemPointerSize};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileTaskExecutor;
use crate::src::copies::base::logging::{CmpEQImpl_const_void_ptr_void_ptr, CmpEQImpl_usize_i32};
use crate::src::copies::base::once::CallOnce_1bec;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_BoundedPageAllocator_0, make_unique_GlobalSafepoint_0, make_unique_MemoryPool_0,
    make_unique_OptimizingCompileTaskExecutor_0, make_unique_ReadOnlyArtifacts_0,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::code_range::CodeRange;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_constants::MemoryChunkConstants;
use crate::src::heap::memory_pool::{MemoryPool, MemoryPool_Config, MemoryPool_ReleasePooledChunksTask_RunInternal_Lambda};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlyArtifacts;
use crate::src::heap::safepoint::GlobalSafepoint;
use crate::src::heap::trusted_range::TrustedRange;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::utils::allocation::{
    GetPlatformPageAllocator, GetPlatformVirtualAddressSpace, VirtualMemoryCage, VirtualMemoryCage_ReservationParams,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, flat_hash_set_Isolate_ptr_Hash_fdf1,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_60269,
    raw_hash_set_FlatHashSetPolicy_Isolate_ptr_iterator,
};

impl IsolateGroup_BasePageTableEntry {
    pub unsafe fn SetMetadata(this: *mut Self, metadata: *mut BasePage, isolate: *mut Isolate) {
        (*this).metadata_ = metadata;
        // Read-only and shared pages can be accessed from any isolate, mark the entry
        // with the sentinel.
        if !metadata.is_null() && (BasePage::IsReadOnlyPage(metadata) || BasePage::is_writable_shared(metadata)) {
            (*this).isolate_ = Self::kReadOnlyOrSharedEntryIsolateSentinel as *mut Isolate;
            return;
        }
        (*this).isolate_ = isolate;
    }
}

pub static IsolateGroup_default_isolate_group_: rt::Global<*mut IsolateGroup> =
    rt::Global::new(std::ptr::null_mut::<IsolateGroup>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageReservationParams {
    pub base: VirtualMemoryCage_ReservationParams,
}

impl PtrComprCageReservationParams {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(VirtualMemoryCage_ReservationParams) };
        this.base.page_allocator = GetPlatformPageAllocator();
        this.base.reservation_size = kPtrComprCageReservationSize;
        this.base.base_alignment = kPtrComprCageBaseAlignment;
        // Simplify BoundedPageAllocator's life by configuring it to use same page
        // size as the Heap will use (MemoryChunk::kPageSize).
        this.base.page_size = RoundUp_usize(
            1 << kPageSizeBits,
            ((**(this.base.page_allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(
                this.base.page_allocator,
            ) as isize,
        );
        this.base.requested_start_hint = RoundDown_usize(
            ((**(this.base.page_allocator as *const *const PageAllocator_vtable)).GetRandomMmapAddr)(
                this.base.page_allocator,
            ) as usize,
            this.base.base_alignment as isize,
        );
        this.base.permissions = PageAllocator::kNoAccess;
        this.base.page_initialization_mode = page_initialization_mode::kAllocatedPagesCanBeUninitialized;
        this.base.page_freeing_mode = page_freeing_mode::kMakeInaccessible;
        this
    }
}

impl IsolateGroup {
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).memory_pool_.to_bool() {
            MemoryPool::TearDown((*this).memory_pool_.op_arrow());
        }
        VirtualMemoryCage::Free(&raw mut (*this).trusted_range_.base);
        // Reset before `reservation_` for pointer compression but disabled external
        // code space.
        unique_ptr_CodeRange::reset_CodeRange_ptr(&raw mut (*this).code_range_, std::ptr::null_mut::<CodeRange>());
        VirtualMemoryCage::Free(&raw mut (*this).reservation_);
        Sandbox::TearDown((*this).sandbox_);
        if !(*this).process_wide_ {
            if !(*this).sandbox_.is_null() {
                Sandbox::dtor((*this).sandbox_);
                rt::operator_delete((*this).sandbox_ as *mut rt::c_void);
            }
        }
        TrustedRange::dtor(&raw mut (*this).trusted_range_);
        flat_hash_set_Isolate_ptr_Hash_fdf1::absl_dtor_9d6e1(&raw mut (*this).isolates_);
        unique_ptr_OptimizingCompileTaskExecutor::__Cr_dtor_e67d9(&raw mut (*this).optimizing_compile_task_executor_);
        unique_ptr_GlobalSafepoint::__Cr_dtor_1f442(&raw mut (*this).global_safepoint_);
        unique_ptr_ReadOnlyArtifacts::__Cr_dtor_06044(&raw mut (*this).read_only_artifacts_);
        Mutex::dtor(&raw mut (*this).mutex_);
        unique_ptr_CodeRange::__Cr_dtor_1b033(&raw mut (*this).code_range_);
        unique_ptr_MemoryPool::__Cr_dtor_c734a(&raw mut (*this).memory_pool_);
        VirtualMemoryCage::dtor(&raw mut (*this).reservation_);
        __Cr_unique_ptr_PageAllocator_3c9d7::__Cr_dtor_f77a7(&raw mut (*this).read_only_page_allocator_);
    }

    pub unsafe fn Initialize(this: *mut Self, process_wide: bool, sandbox: *mut Sandbox) {
        // metadata_pointer_table_ is a large array (~512K), which is initially
        // zero-filled and is only partly used at runtime.
        // Tell the OS to reclaim this memory for now and zero-fill on demand if we
        // actually need more of the table.
        let as_ = GetPlatformVirtualAddressSpace();
        let page_size = VirtualAddressSpace::page_size(as_);
        let start = &raw mut (*this).metadata_pointer_table_ as usize;
        let start_aligned = RoundUp_usize(start, page_size as isize);
        let discard_len = RoundDown_usize(
            size_of::<[IsolateGroup_BasePageTableEntry; MemoryChunkConstants::kMetadataPointerTableSize]>()
                .wrapping_sub(start_aligned.wrapping_sub(start)),
            page_size as isize,
        );
        ((**(as_ as *const *const VirtualAddressSpace_vtable)).DiscardSystemPages)(as_, start_aligned, discard_len);
        rt::check!(Sandbox::is_initialized(sandbox), V8_Fatal, c"sandbox->is_initialized()");
        (*this).process_wide_ = process_wide;
        let mut params = PtrComprCageReservationParams::new();
        let this_1 = Sandbox::address_space(sandbox);
        let base: usize = ((**(this_1 as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
            this_1,
            Sandbox::base(sandbox),
            params.base.reservation_size,
            params.base.base_alignment,
            page_permissions::kNoAccess,
        );
        let _cmp = CmpEQImpl_usize_usize(Sandbox::base(sandbox), base);
        rt::check!(_cmp, V8_Fatal, c"sandbox->base() == base");
        let existing_reservation = AddressRegion::new_usize(base, params.base.reservation_size);
        params.base.page_allocator = Sandbox::page_allocator(sandbox);
        if !VirtualMemoryCage::InitReservation(
            &raw mut (*this).reservation_,
            &raw const params.base,
            existing_reservation,
        ) {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Failed to reserve virtual memory for process-wide V8 pointer compression cage".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        (*this).page_allocator_ =
            VirtualMemoryCage::page_allocator(&raw const (*this).reservation_) as *mut PageAllocator;
        (*this).pointer_compression_cage_ = &raw mut (*this).reservation_;
        let cage_base = VirtualMemoryCage::base(&raw const (*this).reservation_) as *mut rt::c_void;
        let read_only_reservation_start = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable))
            .AllocatePages)(
            (*this).page_allocator_,
            cage_base,
            kContiguousReadOnlyReservationSize,
            MemoryChunk::GetAlignmentForAllocation() as usize,
            PageAllocator::kNoAccess,
        ) as *const rt::c_void;
        let _cmp = CmpEQImpl_const_void_ptr_void_ptr(read_only_reservation_start, cage_base);
        rt::check!(_cmp, V8_Fatal, c"read_only_reservation_start == cage_base");
        __Cr_unique_ptr_PageAllocator_3c9d7::op_assign_af34(
            &raw mut (*this).read_only_page_allocator_,
            &mut rt::scoped(make_unique_BoundedPageAllocator_0(
                (*this).page_allocator_,
                read_only_reservation_start as usize,
                kContiguousReadOnlyReservationSize,
                kRegularPageSize as usize,
                page_initialization_mode::kAllocatedPagesCanBeUninitialized,
                page_freeing_mode::kMakeInaccessible,
            ))
            .0,
        );
        if !TrustedRange::InitReservation(&raw mut (*this).trusted_range_, kMaximalTrustedRangeSize) {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Failed to reserve virtual memory for TrustedRange".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        (*this).trusted_pointer_compression_cage_ = &raw mut (*this).trusted_range_ as *mut VirtualMemoryCage;
        (*this).sandbox_ = sandbox;
        unique_ptr_OptimizingCompileTaskExecutor::op_assign_unique_ptr_OptimizingCompileTaskExecutor_ref(
            &raw mut (*this).optimizing_compile_task_executor_,
            &mut rt::scoped(make_unique_OptimizingCompileTaskExecutor_0()).0,
        );
        if (*v8_flags.p()).memory_pool.to_bool() {
            unique_ptr_MemoryPool::op_assign_unique_ptr_MemoryPool_ref(
                &raw mut (*this).memory_pool_,
                &mut rt::scoped(make_unique_MemoryPool_0(
                    this,
                    MemoryPool_Config {
                        single_threaded: (*v8_flags.p()).single_threaded.to_bool(),
                        share_memory_on_teardown: (*v8_flags.p()).memory_pool_share_memory_on_teardown.to_bool(),
                        trace_gc_nvp: (*v8_flags.p()).trace_gc_nvp.to_bool(),
                        max_large_page_pool_size: (*v8_flags.p()).max_large_page_pool_size.to_usize(),
                        timeout_in_sec: (*v8_flags.p()).memory_pool_timeout.to_usize(),
                    },
                ))
                .0,
            );
        }
    }

    pub unsafe fn InitializeOncePerProcess() {
        rt::check!(
            (*IsolateGroup_default_isolate_group_.p()).is_null(),
            V8_Fatal,
            c"(default_isolate_group_) == nullptr"
        );
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1);
        *IsolateGroup_default_isolate_group_.p() = p_1;
        let group = Self::GetDefault();
        Self::Initialize(group, true, Sandbox::GetDefault());
        rt::check!(!(*group).page_allocator_.is_null(), V8_Fatal, c"(group->page_allocator_) != nullptr");
        V8HeapCompressionSchemeImpl::<MainCage>::internal_InitBase_usize_1f7b3(Self::GetPtrComprCageBase(group));
        V8HeapCompressionSchemeImpl::<TrustedCage>::internal_InitBase_usize_eb6a4(Self::GetTrustedPtrComprCageBase(
            group,
        ));
        // Speculatively set the code cage base to the same value in case jitless
        // mode will be used. Once the process-wide CodeRange instance is created
        // the code cage base will be set accordingly.
        ExternalCodeCompressionScheme::InitBase(V8HeapCompressionSchemeImpl::<MainCage>::internal_base_690a9());
    }

    pub unsafe fn TearDownOncePerProcess() { Self::ReleaseDefault(); }

    /// Release a reference on an isolate group, possibly freeing any shared memory
    /// resources.
    pub unsafe fn Release(this: *mut Self) {
        if __Cr___atomic_base_b8bb1::<i32>::__Cr_op_dec_cd203(&raw mut (*this).reference_count_.base) == 0 {
            if !this.is_null() {
                Self::dtor(this);
                rt::operator_delete(this as *mut rt::c_void);
            }
        }
    }
}

pub unsafe fn InitCodeRangeOnce(
    code_range_member: *mut unique_ptr_CodeRange,
    page_allocator: *mut PageAllocator,
    requested_size: usize,
    immutable: bool,
) {
    let code_range = rt::operator_new(size_of::<CodeRange>()) as *mut CodeRange;
    *code_range = rt::zeroed!(CodeRange);
    CodeRange::ctor(code_range);
    if !CodeRange::InitReservation(code_range, page_allocator, requested_size, immutable) {
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"Failed to reserve virtual memory for CodeRange".as_ptr(),
            V8_kNoOOMDetails.p(),
        );
    }
    unique_ptr_CodeRange::reset_CodeRange_ptr(code_range_member, code_range);
    ExternalCodeCompressionScheme::InitBase(ExternalCodeCompressionScheme::PrepareCageBaseAddress(
        VirtualMemoryCage::base(code_range as *const VirtualMemoryCage),
    ));
}

impl IsolateGroup {
    pub unsafe fn EnsureCodeRange(this: *mut Self, requested_size: usize) -> *mut CodeRange {
        CallOnce_1bec(
            &raw mut (*this).init_code_range_,
            Some(InitCodeRangeOnce),
            &raw mut (*this).code_range_,
            (*this).page_allocator_,
            requested_size,
            (*this).process_wide_,
        );
        (*this).code_range_.get()
    }

    pub unsafe fn InitializeReadOnlyArtifacts(this: *mut Self) -> *mut ReadOnlyArtifacts {
        unique_ptr_ReadOnlyArtifacts::op_assign_unique_ptr_ReadOnlyArtifacts_ref(
            &raw mut (*this).read_only_artifacts_,
            &mut rt::scoped(make_unique_ReadOnlyArtifacts_0()).0,
        );
        (*this).read_only_artifacts_.get()
    }

    /// Unlike page_allocator() this one is supposed to be used for allocation
    /// of memory for array backing stores or Wasm memory. When pointer compression
    /// is enabled it allocates memory outside of the pointer compression
    /// cage. When sandbox is enabled, it allocates memory within the sandbox.
    pub unsafe fn GetBackingStorePageAllocator(this: *mut Self) -> weak_ptr<PageAllocator> {
        Sandbox::page_allocator_weak(Self::sandbox(this))
    }

    pub unsafe fn SetupReadOnlyHeap(
        this: *mut Self,
        isolate: *mut Isolate,
        read_only_snapshot_data: *mut SnapshotData,
        can_rehash: bool,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        ReadOnlyHeap::SetUp(isolate, read_only_snapshot_data, can_rehash);
    }

    pub unsafe fn AddIsolate(this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let inserted = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Isolate>>::insert_Isolate_ptr(
            &raw mut (*this).isolates_.base,
            isolate,
        )
        .second;
        rt::check!(inserted, V8_Fatal, c"inserted");
        if __atomic_base_Isolate_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).main_isolate_.base,
            memory_order_relaxed,
        )
        .is_null()
        {
            __atomic_base_Isolate_ptr_0::store(&raw mut (*this).main_isolate_.base, isolate, memory_order_relaxed);
        }
        OptimizingCompileTaskExecutor::EnsureStarted((*this).optimizing_compile_task_executor_.op_arrow());
        if (*v8_flags.p()).shared_heap.to_bool() {
            if !(*this).global_safepoint_.to_bool() {
                unique_ptr_GlobalSafepoint::op_assign_unique_ptr_GlobalSafepoint_ref(
                    &raw mut (*this).global_safepoint_,
                    &mut rt::scoped(make_unique_GlobalSafepoint_0(this)).0,
                );
            }
            if Self::has_shared_space_isolate(this) {
                (*isolate).owns_shareable_data_ = false;
            } else {
                Self::init_shared_space_isolate(this, isolate);
                (*isolate).is_shared_space_isolate_ = true;
            }
        }
    }

    pub unsafe fn RemoveIsolate(this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Isolate>>::size(
            &raw const (*this).isolates_.base,
        ) == 1
        {
            unique_ptr_ReadOnlyArtifacts::reset_ReadOnlyArtifacts_ptr(
                &raw mut (*this).read_only_artifacts_,
                std::ptr::null_mut::<ReadOnlyArtifacts>(),
            );
            OptimizingCompileTaskExecutor::Stop((*this).optimizing_compile_task_executor_.op_arrow());
            // We are removing the last isolate from the group. If this group has a
            // shared heap, the last isolate has to be the shared space isolate.
            if Isolate::is_shared_space_isolate(isolate) {
                let _cmp = base_CmpEQImpl_T_T_424_ff5e1::<Isolate>(isolate, (*this).shared_space_isolate_);
                rt::check!(_cmp, V8_Fatal, c"isolate == shared_space_isolate_");
                (*this).shared_space_isolate_ = std::ptr::null_mut::<Isolate>();
            }
        } else {
            // The shared space isolate needs to be removed last.
        }
        let _cmp = CmpEQImpl_usize_i32(
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Isolate>>::erase_T(
                &raw mut (*this).isolates_.base,
                &raw const isolate,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"isolates_.erase(isolate) == 1");
        if __atomic_base_Isolate_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).main_isolate_.base,
            memory_order_relaxed,
        ) == isolate
        {
            {
                let mut t_1 = rt::room!(raw_hash_set_FlatHashSetPolicy_Isolate_ptr_iterator);
                __atomic_base_Isolate_ptr_0::store(
                    &raw mut (*this).main_isolate_.base,
                    if container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Isolate>>::empty(
                        &raw const (*this).isolates_.base,
                    ) {
                        std::ptr::null_mut::<Isolate>()
                    } else {
                        t_1 = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Isolate>>::begin::<
                            *mut Isolate,
                        >(&raw mut (*this).isolates_.base);
                        *raw_hash_set_FlatHashSetPolicy_Isolate_ptr_iterator::container_internal_op_deref_const_e3293(
                            &raw const t_1,
                        )
                    },
                    memory_order_relaxed,
                );
            }
        }
    }

    pub unsafe fn GetIsolateCount(this: *mut Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Isolate>>::size(
            &raw const (*this).isolates_.base,
        )
    }

    /// Create a new isolate group, allocating a fresh pointer cage if pointer
    /// compression is enabled.  If new groups cannot be created in this build
    /// configuration, abort.
    ///
    /// The pointer cage for isolates in this group will be released when the
    /// group's refcount drops to zero.  The group's initial refcount is 1.
    pub unsafe fn New() -> *mut Self {
        if !Self::CanCreateNewGroups() {
            rt::fatal!(
                V8_Fatal,
                c"Creation of new isolate groups requires enabling multiple pointer compression cages at build-time"
            );
        }
        let group = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(group);
        let sandbox = Sandbox::New(V8::GetCurrentPlatform(), GetPlatformVirtualAddressSpace());
        Self::Initialize(group, false, sandbox);
        rt::check!(!(*group).page_allocator_.is_null(), V8_Fatal, c"(group->page_allocator_) != nullptr");
        // We need to set this early, because it is needed while initializing the
        // external reference table, eg. in the js_dispatch_table_address and
        // code_pointer_table_address functions.  This is also done in
        // IsolateGroup::InitializeOncePerProcess for the single-IsolateGroup
        // configurations.
        ExternalReferenceTable::InitializeOncePerIsolateGroup(Self::external_ref_table(group));
        group
    }

    /// Only used for testing.
    pub unsafe fn ReleaseDefault() {
        let group = Self::GetDefault();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*group).reference_count_.base.base,
                memory_order_seq_cst,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"group->reference_count_.load() == 1");
        rt::check!(!Self::has_shared_space_isolate(group), V8_Fatal, c"!group->has_shared_space_isolate()");
        Self::Release(group);
        *IsolateGroup_default_isolate_group_.p() = std::ptr::null_mut::<Self>();
    }

    pub unsafe fn GetInSandboxAllocator(this: *mut Self) -> *mut Allocator {
        Sandbox::in_sandbox_allocator((*this).sandbox_)
    }

    pub unsafe fn optimizing_compile_task_executor(this: *mut Self) -> *mut OptimizingCompileTaskExecutor {
        (*this).optimizing_compile_task_executor_.get()
    }
}

/// An IsolateGroup allows an API user to control which isolates get allocated
/// together in a shared pointer cage.
///
/// The standard configuration of V8 is to enable pointer compression and to
/// allocate all isolates in a single shared pointer cage
/// (V8_COMPRESS_POINTERS_IN_SHARED_CAGE).  This also enables the sandbox
/// (V8_ENABLE_SANDBOX), of which there can currently be only one per process, as
/// it requires a large part of the virtual address space.
///
/// The standard configuration comes with a limitation, in that the total size of
/// the compressed pointer cage is limited to 4 GB.  Some API users would like
/// pointer compression but also want to avoid the 4 GB limit of the shared
/// pointer cage.  Isolate groups allow users to declare which isolates should be
/// co-located in a single pointer cage.
///
/// Isolate groups are useful only if pointer compression is enabled.  Otherwise,
/// the isolate could just allocate pages from the global system allocator;
/// there's no need to stay within any particular address range.  If pointer
/// compression is disabled, there is just one global isolate group.
///
/// Note that JavaScript objects can only be passed between isolates of the same
/// group.  Ensuring this invariant is the responsibility of the API user.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateGroup {
    pub reference_count_: atomic_i32,
    pub page_allocator_: *mut PageAllocator,
    pub read_only_page_allocator_: __Cr_unique_ptr_PageAllocator_3c9d7,
    pub trusted_pointer_compression_cage_: *mut VirtualMemoryCage,
    pub pointer_compression_cage_: *mut VirtualMemoryCage,
    pub reservation_: VirtualMemoryCage,
    pub memory_pool_: unique_ptr_MemoryPool,
    pub init_code_range_: atomic_u8,
    pub code_range_: unique_ptr_CodeRange,
    pub external_ref_table_: [usize; ExternalReferenceTable::kSizeIsolateIndependent as usize],
    pub process_wide_: bool,
    /// Mutex used to synchronize adding and removing of isolates to this group. It
    /// is also used to ensure that ReadOnlyArtifacts creation is only done once.
    pub mutex_: Mutex,
    pub read_only_artifacts_: unique_ptr_ReadOnlyArtifacts,
    pub shared_read_only_heap_: *mut ReadOnlyHeap,
    pub shared_space_isolate_: *mut Isolate,
    /// Used to track and safepoint all isolates in this isolate group.
    pub global_safepoint_: unique_ptr_GlobalSafepoint,
    pub optimizing_compile_task_executor_: unique_ptr_OptimizingCompileTaskExecutor,
    /// Set of isolates currently in the IsolateGroup. Guarded by mutex_.
    pub isolates_: flat_hash_set_Isolate_ptr_Hash_fdf1,
    /// The first isolate to join the group. However, it will be replaced by
    /// another isolate if that isolate tears down before all other isolates have
    /// left (which can happen when --shared-heap is disabled). Atomic because
    /// main_isolate() is read without holding mutex_ while RemoveIsolate() may
    /// reassign it under mutex_.
    pub main_isolate_: __Cr_atomic_d8969<*mut Isolate>,
    pub sandbox_: *mut Sandbox,
    pub metadata_pointer_table_: [IsolateGroup_BasePageTableEntry; MemoryChunkConstants::kMetadataPointerTableSize],
    pub trusted_range_: TrustedRange,
}
const _: () = assert!(size_of::<IsolateGroup_BasePageTableEntry>() == (2 * kSystemPointerSize) as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateGroup_BasePageTableEntry {
    pub metadata_: *mut BasePage,
    pub isolate_: *mut Isolate,
}

impl IsolateGroup_BasePageTableEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { metadata_: std::ptr::null_mut::<BasePage>(), isolate_: std::ptr::null_mut::<Isolate>() }
    }

    /// This indicates that the metadata entry can be read from any isolates
    /// (in essence, for the read-only or shared pages).
    pub const kReadOnlyOrSharedEntryIsolateSentinel: usize = usize::MAX;

    #[inline]
    pub unsafe fn CheckIfMetadataAccessibleFromIsolate(self, isolate: *const Isolate) {
        if self.isolate_ == Self::kReadOnlyOrSharedEntryIsolateSentinel as *mut Isolate {
            return;
        }
        // This should be a `SBXCHECK_EQ()` which doesn't currently work as we
        // don't allow nesting of DisallowSandboxAccess in AllowSandboxAccess
        // scopes. There's no sandbox access in the condition so this replacement
        // is fine.
        let _cmp = base_CmpEQImpl_T_T_424_2232d::<Isolate, Isolate>(self.isolate_, isolate);
        rt::check!(_cmp, V8_Fatal, c"isolate_ == isolate");
    }

    #[inline]
    pub unsafe fn metadata(self) -> *mut BasePage { self.metadata_ }
}

impl IsolateGroup {
    /// InitializeOncePerProcess should be called early on to initialize the
    /// process-wide group.
    #[inline]
    pub unsafe fn AcquireDefault() -> *mut Self { Self::Acquire(Self::GetDefault()) }

    /// Return true if we can create additional isolate groups: only the case if
    /// multiple pointer cages were configured in at build-time.
    #[inline]
    pub unsafe fn CanCreateNewGroups() -> bool { false }

    /// Obtain a fresh reference on the isolate group.
    #[inline]
    pub unsafe fn Acquire(this: *mut Self) -> *mut Self {
        __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(&raw mut (*this).reference_count_.base, 0);
        this
    }

    #[inline]
    pub unsafe fn page_allocator(this: *const Self) -> *mut PageAllocator { (*this).page_allocator_ }

    #[inline]
    pub unsafe fn read_only_page_allocator(this: *const Self) -> *mut PageAllocator {
        if (*this).read_only_page_allocator_.to_bool() {
            return (*this).read_only_page_allocator_.get();
        }
        (*this).page_allocator_
    }

    #[inline]
    pub unsafe fn GetPtrComprCage(this: *const Self) -> *mut VirtualMemoryCage { (*this).pointer_compression_cage_ }

    #[inline]
    pub unsafe fn GetTrustedPtrComprCage(this: *const Self) -> *mut VirtualMemoryCage {
        (*this).trusted_pointer_compression_cage_
    }

    #[inline]
    pub unsafe fn GetPtrComprCageBase(this: *const Self) -> usize {
        VirtualMemoryCage::base(Self::GetPtrComprCage(this))
    }

    #[inline]
    pub unsafe fn GetTrustedPtrComprCageBase(this: *const Self) -> usize {
        VirtualMemoryCage::base(Self::GetTrustedPtrComprCage(this))
    }

    #[inline]
    pub unsafe fn GetCodeRange(this: *const Self) -> *mut CodeRange { (*this).code_range_.get() }

    #[inline]
    pub unsafe fn current() -> *mut Self { Self::GetDefault() }

    #[inline]
    pub unsafe fn external_ref_table(this: *mut Self) -> __Cr_span_af3c9<usize> {
        <__Cr_span_af3c9<usize>>::__Cr_new_T_452_e3f5f::<1578>(&raw mut (*this).external_ref_table_)
    }

    #[inline]
    pub unsafe fn has_shared_space_isolate(this: *const Self) -> bool { !(*this).shared_space_isolate_.is_null() }

    #[inline]
    pub unsafe fn shared_space_isolate(this: *const Self) -> *mut Isolate { (*this).shared_space_isolate_ }

    #[inline]
    pub unsafe fn init_shared_space_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).shared_space_isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn global_safepoint(this: *const Self) -> *mut GlobalSafepoint { (*this).global_safepoint_.get() }

    #[inline]
    pub unsafe fn shared_read_only_heap(this: *const Self) -> *mut ReadOnlyHeap { (*this).shared_read_only_heap_ }

    #[inline]
    pub unsafe fn set_shared_read_only_heap(this: *mut Self, heap: *mut ReadOnlyHeap) {
        (*this).shared_read_only_heap_ = heap;
    }

    #[inline]
    pub unsafe fn read_only_artifacts(this: *mut Self) -> *mut ReadOnlyArtifacts { (*this).read_only_artifacts_.get() }

    #[inline]
    pub unsafe fn sandbox(this: *mut Self) -> *mut Sandbox { (*this).sandbox_ }

    #[inline]
    pub unsafe fn metadata_pointer_table(this: *mut Self) -> *mut IsolateGroup_BasePageTableEntry {
        &raw mut (*this).metadata_pointer_table_ as *mut IsolateGroup_BasePageTableEntry
    }

    #[inline]
    pub unsafe fn main_isolate(this: *const Self) -> *mut Isolate {
        __atomic_base_Isolate_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).main_isolate_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn memory_pool(this: *const Self) -> *mut MemoryPool { (*this).memory_pool_.get() }

    #[inline]
    pub unsafe fn FindAnotherIsolateLocked_Lambda(
        this: *mut Self,
        isolate: *mut Isolate,
        callback: MemoryPool_ReleasePooledChunksTask_RunInternal_Lambda,
    ) -> bool {
        // Holding this mutex while invoking the callback avoids the isolate tearing
        // down in the mean time.
        let _group_guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(&raw mut (*this).mutex_));
        let mut target_isolate: *mut Isolate = std::ptr::null_mut::<Isolate>();
        // main_isolate_ can be set nullptr when the IsolateGroup is being
        // destructed.
        let main_ = __atomic_base_Isolate_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).main_isolate_.base,
            memory_order_relaxed,
        );
        if main_.is_null() {
            return false;
        }
        if main_ != isolate {
            target_isolate = main_;
        } else {
            let mut begin_1 = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Isolate>>::begin::<
                *mut Isolate,
            >(&raw mut (*this).isolates_.base);
            let end_1 = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut Isolate>>::end::<*mut Isolate>(
                &raw mut (*this).isolates_.base,
            );
            while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<
                FlatHashSetPolicy<*mut Isolate>,
                *mut Isolate,
            >(&raw const begin_1, &raw const end_1)
            {
                let entry =
                    *raw_hash_set_FlatHashSetPolicy_Isolate_ptr_iterator::container_internal_op_deref_const_e3293(
                        &raw const begin_1,
                    );
                if entry != isolate {
                    target_isolate = entry;
                    break;
                }
                raw_hash_set_FlatHashSetPolicy_Isolate_ptr_iterator::op_inc(&raw mut begin_1);
            }
        }
        if !target_isolate.is_null() {
            MemoryPool_ReleasePooledChunksTask_RunInternal_Lambda::call(&raw const callback, target_isolate);
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn GetDefault() -> *mut Self { *IsolateGroup_default_isolate_group_.p() }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).reference_count_ = atomic_i32::__Cr_new_T_c444d(1);
        (*this).page_allocator_ = std::ptr::null_mut::<PageAllocator>();
        (*this).read_only_page_allocator_ = __Cr_unique_ptr_PageAllocator_3c9d7::new_157();
        (*this).trusted_pointer_compression_cage_ = std::ptr::null_mut::<VirtualMemoryCage>();
        (*this).pointer_compression_cage_ = std::ptr::null_mut::<VirtualMemoryCage>();
        VirtualMemoryCage::ctor(&raw mut (*this).reservation_);
        (*this).memory_pool_ = unique_ptr_MemoryPool::new_157();
        (*this).init_code_range_ = atomic_u8::__Cr_new_T_c444d(0);
        (*this).code_range_ = unique_ptr_CodeRange::new_157();
        (*this).external_ref_table_ = {
            let mut v_1: [usize; 1578] = [0; 1578];
            v_1[0] = 0;
            v_1
        };
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).read_only_artifacts_ = unique_ptr_ReadOnlyArtifacts::new_157();
        (*this).shared_read_only_heap_ = std::ptr::null_mut::<ReadOnlyHeap>();
        (*this).shared_space_isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).global_safepoint_ = unique_ptr_GlobalSafepoint::new_157();
        (*this).optimizing_compile_task_executor_ = unique_ptr_OptimizingCompileTaskExecutor::new_157();
        (*this).isolates_ = flat_hash_set_Isolate_ptr_Hash_fdf1::absl_new_5aaa5();
        (*this).main_isolate_ = __Cr_atomic_d8969::<*mut Isolate>::new_T(std::ptr::null_mut::<Isolate>());
        (*this).sandbox_ = std::ptr::null_mut::<Sandbox>();
        rt::construct_array(
            &raw mut (*this).metadata_pointer_table_ as *mut IsolateGroup_BasePageTableEntry,
            rt::len(&raw const (*this).metadata_pointer_table_),
            |e_2| *e_2 = IsolateGroup_BasePageTableEntry::new(),
        );
        TrustedRange::ctor(&raw mut (*this).trusted_range_);
    }
}
