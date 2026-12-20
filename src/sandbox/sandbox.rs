// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandbox.cc, src/sandbox/sandbox.h

use crate::imports::madvise;
use crate::include::v8_internal::{
    GB, MB, kAdditionalTrailingGuardRegionSize, kNullAddress, kSandboxAlignment, kSandboxGuardRegionSize,
    kSandboxMinimumReservationSize, kSandboxSize,
};
use crate::include::v8_platform::{
    Allocator, PageAllocator, Platform, Platform_vtable, SharedMemoryHandle, VirtualAddressSpace,
    VirtualAddressSpace_vtable, page_permissions,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{unique_ptr_RegionAllocator, unique_ptr_VirtualAddressSpace};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bits::IsPowerOfTwo_usize;
use crate::src::base::bounds::IsInHalfOpenRange_usize_usize;
use crate::src::base::cpu::cpu::CPU;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::{RoundDown_usize, RoundUp_usize};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::region_allocator::{RegionAllocator, region_allocator_allocation_strategy};
use crate::src::base::sys_info::SysInfo;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::base::bits::CountLeadingZeros_usize_64;
use crate::src::copies::lib::__memory::shared_ptr::make_shared_2b21;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_EmulatedVirtualAddressSubspace_0, make_unique_RegionAllocator_0, make_unique_d878,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::sandbox::code_entrypoint_tag::kCodeEntrypointTagMask;
use crate::src::sandbox::sandbox_zero_segment::kMinZeroSegmentSize;
use crate::src::trap_handler::handler_outside::{RegisterV8Sandbox, UnregisterV8Sandbox};

/// Exclude a large virtual reservation from core dumps. Without this, the
/// kernel walks the multi-TB sandbox reservation when writing a coredump,
/// which can take minutes even though almost none of it is resident. See
/// core(5) on MADV_DONTDUMP. No-op on non-Linux platforms; other OSes either
/// already skip PROT_NONE mappings or don't expose an equivalent knob.
pub unsafe fn ExcludeReservationFromCoreDump(base: usize, size: usize) {
    // Best-effort: ignore failures (e.g. old kernels without MADV_DONTDUMP).
    madvise(base as *mut rt::c_void, size, 16);
}

/// Default in-sandbox allocator that is shared by all ArraybufferAllocator
/// default implementations and the per-IsolateGroup in-sandbox allocator.
///
/// This allocator is not optimized for performance! See
/// `v8::V8::SetInSandboxAllocator()` to set a different allocator.
///
/// The allocator only lazily initializes itself on first operation as it is
/// assumed that it is replaced with a different allocator for production use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultInSandboxAllocator {
    pub base: Allocator,
    pub region_alloc_: unique_ptr_RegionAllocator,
    pub end_of_accessible_region_: usize,
    pub sandbox_: *mut Sandbox,
    pub mutex_: Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultInSandboxAllocator_vtable {
    pub destroy: unsafe fn(*mut DefaultInSandboxAllocator),
    pub delete: unsafe fn(*mut DefaultInSandboxAllocator),
    pub Allocate: unsafe fn(*mut DefaultInSandboxAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut DefaultInSandboxAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitializedOrCrash: unsafe fn(*mut DefaultInSandboxAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut DefaultInSandboxAllocator, *mut rt::c_void),
}

pub static DefaultInSandboxAllocator_VTABLE: rt::Const<(rt::VTable<DefaultInSandboxAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultInSandboxAllocator_vtable {
            destroy: DefaultInSandboxAllocator::dtor,
            delete: |p0| unsafe {
                DefaultInSandboxAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Allocate: DefaultInSandboxAllocator::Allocate,
            AllocateUninitialized: DefaultInSandboxAllocator::AllocateUninitialized,
            AllocateUninitializedOrCrash: DefaultInSandboxAllocator::AllocateUninitializedOrCrash,
            Free: DefaultInSandboxAllocator::Free,
        },
    },));

impl DefaultInSandboxAllocator {
    /// Use a region allocator with a "page size" of 128 bytes as a reasonable
    /// compromise between the number of regions it has to manage and the amount
    /// of memory wasted due to rounding allocation sizes up to the page size.
    pub const kAllocationGranularity: usize = 128;

    /// The backing memory's accessible region is grown in chunks of this size.
    pub const kChunkSize: usize = (1 * MB) as usize;

    #[inline]
    pub unsafe fn is_initialized(this: *const Self) -> bool { (*this).region_alloc_.to_bool() }

    pub unsafe fn ctor(this: *mut Self, sandbox: *mut Sandbox) {
        *(this as *mut Allocator) = Allocator::new();
        (*this).base.vptr = &raw const DefaultInSandboxAllocator_VTABLE.0.0.slots as *const rt::Table;
        (*this).region_alloc_ = unique_ptr_RegionAllocator::new_157();
        (*this).end_of_accessible_region_ = 0;
        (*this).sandbox_ = sandbox;
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline(never)]
    pub unsafe fn LazyInitialize(this: *mut Self) {
        rt::check!(Sandbox::is_initialized((*this).sandbox_), V8_Fatal, c"sandbox_->is_initialized()");
        let max_backing_memory_size = (16 * GB as u64) as usize;
        let min_backing_memory_size = (1 * GB as u64) as usize;
        let mut backing_memory_size = max_backing_memory_size;
        let mut backing_memory_base: usize = 0;
        while backing_memory_base == 0 && backing_memory_size >= min_backing_memory_size {
            let this_1 = Sandbox::address_space((*this).sandbox_);
            backing_memory_base = ((**(this_1 as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
                this_1,
                VirtualAddressSpace::kNoHint,
                backing_memory_size,
                Self::kChunkSize,
                page_permissions::kNoAccess,
            );
            if backing_memory_base == 0 {
                backing_memory_size = backing_memory_size / 2;
            }
        }
        if backing_memory_base == 0 {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Could not reserve backing memory for ArrayBufferAllocators".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        unique_ptr_RegionAllocator::op_assign_unique_ptr_RegionAllocator_ref(
            &raw mut (*this).region_alloc_,
            &mut rt::scoped(make_unique_RegionAllocator_0(
                backing_memory_base,
                backing_memory_size,
                Self::kAllocationGranularity,
            ))
            .0,
        );
        (*this).end_of_accessible_region_ = RegionAllocator::begin((*this).region_alloc_.op_arrow());
    }

    pub unsafe fn dtor(this: *mut Self) {
        // The sandbox may already have been torn down, in which case there's no
        // need to free any memory.
        if Self::is_initialized(this) && Sandbox::is_initialized((*this).sandbox_) {
            let this_1 = Sandbox::address_space((*this).sandbox_);
            ((**(this_1 as *const *const VirtualAddressSpace_vtable)).FreePages)(
                this_1,
                RegionAllocator::begin((*this).region_alloc_.op_arrow()),
                RegionAllocator::size((*this).region_alloc_.op_arrow()),
            );
        }
        (*this).sandbox_ = std::ptr::null_mut::<Sandbox>();
        unique_ptr_RegionAllocator::reset_RegionAllocator_ptr(
            &raw mut (*this).region_alloc_,
            std::ptr::null_mut::<RegionAllocator>(),
        );
        Mutex::dtor(&raw mut (*this).mutex_);
        unique_ptr_RegionAllocator::__Cr_dtor_752c7(&raw mut (*this).region_alloc_);
        Allocator::dtor(this as *mut Allocator);
    }

    pub unsafe fn Allocate(this: *mut Self, mut length: usize) -> *mut rt::c_void {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if !Self::is_initialized(this) {
            Self::LazyInitialize(this);
        }
        length = RoundUp_usize(length, Self::kAllocationGranularity as isize);
        let region = RegionAllocator::AllocateRegion(
            (*this).region_alloc_.op_arrow(),
            length,
            region_allocator_allocation_strategy::kFirstFit,
        );
        if region == RegionAllocator::kAllocationFailure {
            return std::ptr::null_mut::<rt::c_void>();
        }
        // Check if the memory is inside the accessible region. If not, grow it.
        let end = region.wrapping_add(length);
        let mut length_to_memset = length;
        if end > (*this).end_of_accessible_region_ {
            let new_end_of_accessible_region = RoundUp_usize(end, Self::kChunkSize as isize);
            let size = new_end_of_accessible_region.wrapping_sub((*this).end_of_accessible_region_);
            let this_1 = Sandbox::address_space((*this).sandbox_);
            if !((**(this_1 as *const *const VirtualAddressSpace_vtable)).SetPagePermissions)(
                this_1,
                (*this).end_of_accessible_region_,
                size,
                page_permissions::kReadWrite,
            ) {
                if RegionAllocator::FreeRegion(
                    (*this).region_alloc_.op_arrow(),
                    region,
                    std::ptr::null_mut::<AddressRegion>(),
                ) == 0
                {
                    V8::FatalProcessOutOfMemory(
                        std::ptr::null_mut::<Isolate>(),
                        c"SandboxedArrayBufferAllocator::Allocate()".as_ptr(),
                        V8_kNoOOMDetails.p(),
                    );
                }
                return std::ptr::null_mut::<rt::c_void>();
            }
            // The pages that were inaccessible are guaranteed to be zeroed, so only
            // memset until the previous end of the accessible region.
            length_to_memset = (*this).end_of_accessible_region_.wrapping_sub(region);
            (*this).end_of_accessible_region_ = new_end_of_accessible_region;
        }
        let mem = region as *mut rt::c_void;
        rt::memset(mem, 0i32, length_to_memset);
        mem
    }

    pub unsafe fn AllocateUninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        Self::Allocate(this, length)
    }

    pub unsafe fn AllocateUninitializedOrCrash(this: *mut Self, mut length: usize) -> *mut rt::c_void {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if !Self::is_initialized(this) {
            Self::LazyInitialize(this);
        }
        length = RoundUp_usize(length, Self::kAllocationGranularity as isize);
        let region = RegionAllocator::AllocateRegion(
            (*this).region_alloc_.op_arrow(),
            length,
            region_allocator_allocation_strategy::kFirstFit,
        );
        if region == RegionAllocator::kAllocationFailure {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"SandboxedArrayBufferAllocator::AllocateUninitializedOrCrash()".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        // Check if the memory is inside the accessible region. If not, grow it.
        let end = region.wrapping_add(length);
        if end > (*this).end_of_accessible_region_ {
            let new_end_of_accessible_region = RoundUp_usize(end, Self::kChunkSize as isize);
            let size = new_end_of_accessible_region.wrapping_sub((*this).end_of_accessible_region_);
            let this_1 = Sandbox::address_space((*this).sandbox_);
            if !((**(this_1 as *const *const VirtualAddressSpace_vtable)).SetPagePermissions)(
                this_1,
                (*this).end_of_accessible_region_,
                size,
                page_permissions::kReadWrite,
            ) {
                V8::FatalProcessOutOfMemory(
                    std::ptr::null_mut::<Isolate>(),
                    c"SandboxedArrayBufferAllocator::AllocateUninitializedOrCrash()".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            (*this).end_of_accessible_region_ = new_end_of_accessible_region;
        }
        region as *mut rt::c_void
    }

    pub unsafe fn Free(this: *mut Self, data: *mut rt::c_void) {
        if data.is_null() {
            return;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        rt::check!(Self::is_initialized(this), V8_Fatal, c"is_initialized()");
        let address = data as usize;
        let mut free_region = AddressRegion::new();
        let size = RegionAllocator::FreeRegion((*this).region_alloc_.op_arrow(), address, &raw mut free_region);
        if size == 0 {
            return;
        }
        // Return the memory of chunks that are now entirely free to the OS.
        if free_region.end() == RegionAllocator::end((*this).region_alloc_.op_arrow())
            && free_region.begin() <= (*this).end_of_accessible_region_.wrapping_sub(Self::kChunkSize)
        {
            // The free region reaches the end of the backing memory: shrink the
            // accessible region.
            let new_end_of_accessible_region = RoundUp_usize(free_region.begin(), Self::kChunkSize as isize);
            let size_to_decommit = (*this).end_of_accessible_region_.wrapping_sub(new_end_of_accessible_region);
            let this_1 = Sandbox::address_space((*this).sandbox_);
            if !((**(this_1 as *const *const VirtualAddressSpace_vtable)).DecommitPages)(
                this_1,
                new_end_of_accessible_region,
                size_to_decommit,
            ) {
                V8::FatalProcessOutOfMemory(
                    std::ptr::null_mut::<Isolate>(),
                    c"SandboxedArrayBufferAllocator()".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            (*this).end_of_accessible_region_ = new_end_of_accessible_region;
        } else {
            // Discard the pages; they stay accessible. Only chunks overlapping the
            // freed region can have become entirely free: the rest of |free_region|
            // was free before and was discarded when it became free.
            let chunk_start = RoundUp_usize(free_region.begin(), Self::kChunkSize as isize)
                .max(RoundDown_usize(address, Self::kChunkSize as isize));
            let chunk_end = RoundDown_usize(free_region.end(), Self::kChunkSize as isize)
                .min(RoundUp_usize(address.wrapping_add(size), Self::kChunkSize as isize));
            if chunk_start < chunk_end
                && !{
                    let this_2 = Sandbox::address_space((*this).sandbox_);
                    ((**(this_2 as *const *const VirtualAddressSpace_vtable)).DiscardSystemPages)(
                        this_2,
                        chunk_start,
                        chunk_end.wrapping_sub(chunk_start),
                    )
                }
            {
                V8::FatalProcessOutOfMemory(
                    std::ptr::null_mut::<Isolate>(),
                    c"SandboxedArrayBufferAllocator()".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
        }
    }
}

pub static Sandbox_default_sandbox_: rt::Global<*mut Sandbox> = rt::Global::new(std::ptr::null_mut::<Sandbox>());

/// Best-effort function to determine the approximate size of the virtual
/// address space that can be addressed by this process. Used to determine
/// appropriate sandbox size and placement.
/// The value returned by this function will always be a power of two.
pub unsafe fn DetermineAddressSpaceLimit() -> usize {
    // Assume 48 bits by default, which seems to be the most common configuration.
    let kDefaultVirtualAddressBits: u32 = 48;
    // 36 bits should realistically be the lowest value we could ever see.
    let kMinVirtualAddressBits: u32 = 36;
    let kMaxVirtualAddressBits: u32 = 64;
    let mut hardware_virtual_address_bits = kDefaultVirtualAddressBits;
    rt::local!(cpu, CPU);
    CPU::ctor(cpu);
    if CPU::exposes_num_virtual_address_bits(cpu) {
        hardware_virtual_address_bits = CPU::num_virtual_address_bits(cpu) as u32;
    }
    // Assume virtual address space is split 50/50 between userspace and kernel.
    hardware_virtual_address_bits = hardware_virtual_address_bits.wrapping_sub(1);
    // Check if there is a software-imposed limits on the size of the address
    // space. For example, older Windows versions limit the address space to 8TB:
    // https://learn.microsoft.com/en-us/windows/win32/memory/memory-limits-for-windows-releases).
    let software_limit = SysInfo::AddressSpaceEnd();
    // Compute the next power of two that is larger or equal to the limit.
    let software_virtual_address_bits: u32 =
        64u32.wrapping_sub(CountLeadingZeros_usize_64(software_limit.wrapping_sub(1)));
    // The available address space is the smaller of the two limits.
    let mut virtual_address_bits = hardware_virtual_address_bits.min(software_virtual_address_bits);
    // Guard against nonsensical values.
    if virtual_address_bits < kMinVirtualAddressBits || virtual_address_bits > kMaxVirtualAddressBits {
        virtual_address_bits = kDefaultVirtualAddressBits;
    }
    1u64.wrapping_shl(virtual_address_bits) as usize
}

impl Sandbox {
    /// *
    /// Initializes this sandbox.
    ///
    /// This will allocate the virtual address subspace for the sandbox inside the
    /// provided virtual address space. If a subspace of the required size cannot
    /// be allocated, this method will instead initialize this sandbox as a
    /// partially-reserved sandbox. In that case, a smaller virtual address space
    /// reservation will be used and an EmulatedVirtualAddressSubspace instance
    /// will be created on top of it to back the sandbox. If not enough virtual
    /// address space can be allocated for even a partially-reserved sandbox, then
    /// this method will fail with an OOM crash.
    pub unsafe fn Initialize(this: *mut Self, platform: *mut Platform, vas: *mut VirtualAddressSpace) {
        // Take the size of the virtual address space into account when determining
        // the size of the address space reservation backing the sandbox. For
        // example, if we only have a 40-bit address space, split evenly between
        // userspace and kernel, then userspace can only address 512GB and so we use
        // a quarter of that, 128GB, as maximum reservation size.
        let address_space_limit = DetermineAddressSpaceLimit();
        // Note: this is technically the maximum reservation size excluding the guard
        // regions (which are not created for partially-reserved sandboxes).
        let mut max_reservation_size = address_space_limit / 4;
        // In any case, the sandbox should be smaller than our address space since we
        // otherwise wouldn't always be able to allocate objects inside of it.
        let _cmp = CmpLTImpl_usize_usize(kSandboxSize, address_space_limit);
        rt::check!(_cmp, V8_Fatal, c"kSandboxSize < address_space_limit");
        if !((**(vas as *const *const VirtualAddressSpace_vtable)).CanAllocateSubspaces)(vas) {
            // If we cannot create virtual memory subspaces, we fall back to creating a
            // partially reserved sandbox. This will happen for example on older
            // Windows versions (before Windows 10) where the necessary memory
            // management APIs, in particular, VirtualAlloc2, are not available.
            // Since reserving virtual memory is an expensive operation on Windows
            // before version 8.1 (reserving 1TB of address space will increase private
            // memory usage by around 2GB), we only reserve the minimal amount of
            // address space here. This way, we don't incur the cost of reserving
            // virtual memory, but also don't get the desired security properties as
            // unrelated mappings may end up inside the sandbox.
            max_reservation_size = kSandboxMinimumReservationSize;
        }
        // If the maximum reservation size is less than the size of the sandbox, we
        // can only create a partially-reserved sandbox.
        let mut reservation_size = kSandboxSize.min(max_reservation_size);
        let mut success: bool = if reservation_size < kSandboxSize {
            Self::InitializeAsPartiallyReservedSandbox(this, platform, vas, kSandboxSize, reservation_size)
        } else {
            let use_guard_regions = true;
            Self::Initialize_usize(this, platform, vas, kSandboxSize, use_guard_regions)
        };
        // Fall back to creating a (smaller) partially reserved sandbox.
        while !success && reservation_size > kSandboxMinimumReservationSize {
            reservation_size = reservation_size / 2;
            success = Self::InitializeAsPartiallyReservedSandbox(this, platform, vas, kSandboxSize, reservation_size);
        }
        if !success {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Failed to reserve the virtual address space for the V8 sandbox".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        rt::check!(
            IsTaggingMaskCompatible(kCodeEntrypointTagMask),
            V8_Fatal,
            c"IsTaggingMaskCompatible(kCodeEntrypointTagMask)"
        );
        if (*v8_flags.p()).sandbox_prohibit_insecure_mode.to_bool() {
            if Self::is_partially_reserved(this) || !Self::has_zero_segment(this) {
                V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"Failed to initialize sandbox in a secure mode which is required by --sandbox_prohibit_insecure_mode.".as_ptr(), V8_kNoOOMDetails.p());
            }
        }
        if RegisterV8Sandbox(Self::base(this), Self::size(this)) {
            (*this).trap_handler_initialized_ = true;
        } else {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Failed to allocate sandbox record for trap handling.".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
    }

    /// We allow tests to disable the guard regions around the sandbox. This is
    /// useful for example for tests like the SequentialUnmapperTest which track
    /// page allocations and so would incur a large overhead from the guard
    /// regions. The provided virtual address space must be able to allocate
    /// subspaces. The size must be a multiple of the allocation granularity of the
    /// virtual memory space.
    pub unsafe fn Initialize_usize(
        this: *mut Self,
        platform: *mut Platform,
        vas: *mut VirtualAddressSpace,
        size: usize,
        use_guard_regions: bool,
    ) -> bool {
        rt::check!(!(*this).initialized_, V8_Fatal, c"!initialized_");
        rt::check!(IsPowerOfTwo_usize(size), V8_Fatal, c"base::bits::IsPowerOfTwo(size)");
        rt::check!(
            ((**(vas as *const *const VirtualAddressSpace_vtable)).CanAllocateSubspaces)(vas),
            V8_Fatal,
            c"vas->CanAllocateSubspaces()"
        );
        let mut reservation_size = size;
        let mut true_reservation_size = size;
        if use_guard_regions {
            reservation_size = reservation_size.wrapping_add(2 * kSandboxGuardRegionSize);
            true_reservation_size = reservation_size.wrapping_add(kAdditionalTrailingGuardRegionSize);
        }
        let hint = RoundDown_usize(
            ((**(vas as *const *const VirtualAddressSpace_vtable)).RandomPageAddress)(vas),
            kSandboxAlignment as isize,
        );
        // There should be no executable pages mapped inside the sandbox since
        // those could be corrupted by an attacker and therefore pose a security
        // risk. Furthermore, allowing executable mappings in the sandbox requires
        // MAP_JIT on macOS, which causes fork() to become excessively slow
        // (multiple seconds or even minutes for a 1TB sandbox on macOS 12.X), in
        // turn causing tests to time out. As such, the maximum page permission
        // inside the sandbox should be read + write.
        let kSandboxMaxPermissions = page_permissions::kReadWrite;
        // When sandbox hardware support is available and active, the sandbox address
        // space uses a dedicated memory protection key.
        let sandbox_pkey = __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
        unique_ptr_VirtualAddressSpace::op_assign_unique_ptr_VirtualAddressSpace_ref(
            &raw mut (*this).address_space_,
            &mut rt::scoped(((**(vas as *const *const VirtualAddressSpace_vtable)).AllocateSubspace)(
                vas,
                hint,
                true_reservation_size,
                kSandboxAlignment,
                kSandboxMaxPermissions,
                rt::same_bytes(sandbox_pkey),
                rt::same_bytes(__Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt)),
            ))
            .0,
        );
        if !(*this).address_space_.to_bool() {
            return false;
        }
        {
            rt::temp!(t_2, string);
            let this_1 = (*this).address_space_.op_arrow();
            ((**(this_1 as *const *const VirtualAddressSpace_vtable)).SetName)(this_1, {
                string::ctor_0(t_2.p(), *Sandbox_kSandboxAddressSpaceName.p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        ExcludeReservationFromCoreDump(
            VirtualAddressSpace::base((*this).address_space_.op_arrow()),
            VirtualAddressSpace::size((*this).address_space_.op_arrow()),
        );
        (*this).reservation_base_ = VirtualAddressSpace::base((*this).address_space_.op_arrow());
        (*this).base_ =
            (*this).reservation_base_.wrapping_add(if use_guard_regions { kSandboxGuardRegionSize } else { 0 });
        (*this).size_ = size;
        (*this).end_ = (*this).base_.wrapping_add((*this).size_);
        (*this).reservation_size_ = reservation_size;
        shared_ptr::<PageAllocator, *mut PageAllocator>::op_assign_45ea(
            &raw mut (*this).sandbox_page_allocator_,
            &mut rt::scoped(make_unique_d878((*this).address_space_.get())).0,
        );
        shared_ptr::<Allocator, *mut Allocator>::op_assign_DefaultInSandboxAllocator_0(
            &raw mut (*this).in_sandbox_allocator_,
            &mut rt::scoped(make_shared_2b21(this)).0,
        );
        if use_guard_regions {
            let front = (*this).reservation_base_;
            let back = (*this).end_;
            // These must succeed since nothing was allocated in the subspace yet.
            let this_3 = (*this).address_space_.op_arrow();
            rt::check!(
                ((**(this_3 as *const *const VirtualAddressSpace_vtable)).AllocateGuardRegion)(
                    this_3,
                    front,
                    kSandboxGuardRegionSize
                ),
                V8_Fatal,
                c"address_space_->AllocateGuardRegion(front, kSandboxGuardRegionSize)"
            );
            let this_4 = (*this).address_space_.op_arrow();
            rt::check!(((**(this_4 as *const *const VirtualAddressSpace_vtable)).AllocateGuardRegion)(this_4, back, kSandboxGuardRegionSize + kAdditionalTrailingGuardRegionSize), V8_Fatal, c"address_space_->AllocateGuardRegion( back, kSandboxGuardRegionSize + kAdditionalTrailingGuardRegionSize)");
        }
        (*this).initialized_ = true;
        Self::FinishInitialization(this, platform);
        true
    }

    /// Used when reserving virtual memory is too expensive. A partially reserved
    /// sandbox does not reserve all of its virtual memory and so doesn't have the
    /// desired security properties as unrelated mappings could end up inside of
    /// it and be corrupted. The size and size_to_reserve parameters must be
    /// multiples of the allocation granularity of the virtual address space.
    pub unsafe fn InitializeAsPartiallyReservedSandbox(
        this: *mut Self,
        platform: *mut Platform,
        vas: *mut VirtualAddressSpace,
        size: usize,
        size_to_reserve: usize,
    ) -> bool {
        rt::check!(!(*this).initialized_, V8_Fatal, c"!initialized_");
        rt::check!(IsPowerOfTwo_usize(size), V8_Fatal, c"base::bits::IsPowerOfTwo(size)");
        rt::check!(IsPowerOfTwo_usize(size_to_reserve), V8_Fatal, c"base::bits::IsPowerOfTwo(size_to_reserve)");
        let _cmp = CmpLTImpl_usize_usize(size_to_reserve, size);
        rt::check!(_cmp, V8_Fatal, c"size_to_reserve < size");
        // Use a custom random number generator here to ensure that we get uniformly
        // distributed random numbers. We figure out the available address space
        // ourselves, and so are potentially better positioned to determine a good
        // base address for the sandbox than the embedder.
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor(rng);
        if (*v8_flags.p()).random_seed.to_i32() != 0 {
            RandomNumberGenerator::SetSeed(rng, (*v8_flags.p()).random_seed.to_i32() as isize);
        }
        // We try to ensure that base + size is still (mostly) within the process'
        // address space, even though we only reserve a fraction of the memory. For
        // that, we attempt to map the sandbox into the first half of the usable
        // address space. This keeps the implementation simple and should, In any
        // realistic scenario, leave plenty of space after the actual reservation.
        let address_space_end = DetermineAddressSpaceLimit();
        let highest_allowed_address = address_space_end / 2;
        let kMaxAttempts: i32 = 10;
        let mut i: i32 = 1;
        while i <= kMaxAttempts {
            let mut hint: usize = rt::rem(RandomNumberGenerator::NextInt64(rng) as usize, highest_allowed_address);
            hint = RoundDown_usize(hint, kSandboxAlignment as isize);
            (*this).reservation_base_ = ((**(vas as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
                vas,
                hint,
                size_to_reserve,
                kSandboxAlignment,
                page_permissions::kNoAccess,
            );
            if (*this).reservation_base_ == 0 {
                return false;
            }
            // Take this base if it meets the requirements or if this is the last
            // attempt.
            if (*this).reservation_base_ <= highest_allowed_address || i == kMaxAttempts {
                break;
            }
            // Can't use this base, so free the reservation and try again
            ((**(vas as *const *const VirtualAddressSpace_vtable)).FreePages)(
                vas,
                (*this).reservation_base_,
                size_to_reserve,
            );
            (*this).reservation_base_ = kNullAddress;
            i = i.wrapping_add(1);
        }
        (*this).base_ = (*this).reservation_base_;
        (*this).size_ = size;
        (*this).end_ = (*this).base_.wrapping_add((*this).size_);
        (*this).reservation_size_ = size_to_reserve;
        (*this).initialized_ = true;
        ExcludeReservationFromCoreDump((*this).reservation_base_, (*this).reservation_size_);
        unique_ptr_VirtualAddressSpace::op_assign_965f(
            &raw mut (*this).address_space_,
            &mut rt::scoped(make_unique_EmulatedVirtualAddressSubspace_0(
                vas,
                (*this).reservation_base_,
                (*this).reservation_size_,
                (*this).size_,
            ))
            .0,
        );
        shared_ptr::<PageAllocator, *mut PageAllocator>::op_assign_45ea(
            &raw mut (*this).sandbox_page_allocator_,
            &mut rt::scoped(make_unique_d878((*this).address_space_.get())).0,
        );
        shared_ptr::<Allocator, *mut Allocator>::op_assign_DefaultInSandboxAllocator_0(
            &raw mut (*this).in_sandbox_allocator_,
            &mut rt::scoped(make_shared_2b21(this)).0,
        );
        Self::FinishInitialization(this, platform);
        true
    }

    /// Performs final initialization steps after the sandbox address space has
    /// been initialized. Called from the two Initialize variants above.
    pub unsafe fn FinishInitialization(this: *mut Self, platform: *mut Platform) {
        // Check whether the first 4GB of the process' address space (plus padding for
        // JS/Wasm object field accesses) are reserved. This mitigates Smi/i31ref
        // confusion bugs in which we end up treating a 32-bit value as a pointer.
        (*this).has_zero_segment_ =
            ((**(platform as *const *const Platform_vtable)).GetZeroSegmentSize)(platform) >= kMinZeroSegmentSize;
        // Reserve the last page in the sandbox. This way, we can place inaccessible
        // "objects" (e.g. the empty backing store buffer) there that are guaranteed
        // to cause a fault on any accidental access.
        // Further, this also prevents the accidental construction of invalid
        // SandboxedPointers: if an ArrayBuffer is placed right at the end of the
        // sandbox, an ArrayBufferView could be constructed with byteLength=0 and
        // offset=buffer.byteLength, which would lead to a pointer that points just
        // outside of the sandbox.
        let allocation_granularity = VirtualAddressSpace::allocation_granularity((*this).address_space_.op_arrow());
        let this_1 = (*this).address_space_.op_arrow();
        let success: bool = ((**(this_1 as *const *const VirtualAddressSpace_vtable)).AllocateGuardRegion)(
            this_1,
            (*this).end_.wrapping_sub(allocation_granularity),
            allocation_granularity,
        );
        // If the sandbox is partially-reserved, this operation may fail, for example
        // if the last page is outside of the mappable address space of the process.
        rt::check!(success || Self::is_partially_reserved(this), V8_Fatal, c"success || is_partially_reserved()");
        Self::InitializeConstants(this);
    }

    /// Initialize the constant objects for this sandbox.
    pub unsafe fn InitializeConstants(this: *mut Self) {
        // Place the empty backing store buffer at the end of the sandbox, so that any
        // accidental access to it will most likely hit a guard page.
        Sandbox_SandboxedPointerConstants::set_empty_backing_store_buffer(
            &raw mut (*this).constants_,
            (*this).end_.wrapping_sub(1),
        );
    }

    /// *
    /// Tear down this sandbox.
    ///
    /// This will free the virtual address subspace backing this sandbox.
    pub unsafe fn TearDown(this: *mut Self) {
        if (*this).initialized_ {
            if (*this).trap_handler_initialized_ {
                UnregisterV8Sandbox(Self::base(this), Self::size(this));
                (*this).trap_handler_initialized_ = false;
            }
            // This could be an allocator passed over the API. Destroy it with
            // everything else still being intact.
            shared_ptr::<Allocator, *mut Allocator>::reset(&raw mut (*this).in_sandbox_allocator_);
            // This destroys the sub space and frees the underlying reservation.
            unique_ptr_VirtualAddressSpace::reset_VirtualAddressSpace_ptr(
                &raw mut (*this).address_space_,
                std::ptr::null_mut::<VirtualAddressSpace>(),
            );
            shared_ptr::<PageAllocator, *mut PageAllocator>::reset(&raw mut (*this).sandbox_page_allocator_);
            (*this).base_ = kNullAddress;
            (*this).end_ = kNullAddress;
            (*this).size_ = 0;
            (*this).reservation_base_ = kNullAddress;
            (*this).reservation_size_ = 0;
            (*this).initialized_ = false;
            (*this).has_zero_segment_ = false;
            Sandbox_SandboxedPointerConstants::Reset(&raw mut (*this).constants_);
        }
    }

    pub unsafe fn InitializeDefaultOncePerProcess(platform: *mut Platform, vas: *mut VirtualAddressSpace) {
        if Sandbox_InitializeDefaultOncePerProcess_default_sandbox_guard.begin() {
            LeakyObject::<Self, 104>::base_ctor_233_6b80d(Sandbox_InitializeDefaultOncePerProcess_default_sandbox.p());
            Sandbox_InitializeDefaultOncePerProcess_default_sandbox_guard.end();
        }
        *Sandbox_default_sandbox_.p() =
            LeakyObject::<Self, 104>::base_get_79fc9(Sandbox_InitializeDefaultOncePerProcess_default_sandbox.p());
        Self::Initialize(*Sandbox_default_sandbox_.p(), platform, vas);
    }
}

pub static Sandbox_InitializeDefaultOncePerProcess_default_sandbox: rt::Global<LeakyObject<Sandbox, 104>> =
    rt::Global::zeroed();

pub static Sandbox_InitializeDefaultOncePerProcess_default_sandbox_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Sandbox {
    pub unsafe fn TearDownDefault() { Self::TearDown(Self::GetDefault()); }

    /// Create a new sandbox allocating a fresh pointer cage.
    /// If new sandboxes cannot be created in this build configuration, abort.
    ///
    pub unsafe fn New(platform: *mut Platform, vas: *mut VirtualAddressSpace) -> *mut Self {
        rt::fatal!(
            V8_Fatal,
            c"Creation of new sandboxes requires enabling multiple pointer compression cages at build-time"
        )
    }

    /// Sets a custom in-sandbox allocator that can be retrieved with
    /// `in_sandbox_allocator()`.
    pub unsafe fn set_in_sandbox_allocator(this: *mut Self, mut allocator: shared_ptr<Allocator, *mut Allocator>) {
        let _allocator = rt::guard(&raw mut allocator);
        shared_ptr::<Allocator, *mut Allocator>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).in_sandbox_allocator_,
            &raw mut allocator,
        );
    }
}

/// *
/// The V8 Sandbox.
///
/// When enabled, V8 reserves a large region of virtual address space - the
/// sandbox - and places most of its objects inside of it. It is then assumed
/// that an attacker can, by exploiting a vulnerability in V8, corrupt memory
/// inside the sandbox arbitrarily and from different threads. The sandbox
/// attempts to stop an attacker from corrupting other memory in the process.
///
/// The sandbox relies on a number of different mechanisms to achieve its goal.
/// For example, objects inside the sandbox can reference each other through
/// offsets from the start of the sandbox ("sandboxed pointers") instead of raw
/// pointers, and external objects can be referenced through indices into a
/// per-Isolate table of external pointers ("sandboxed external pointers").
///
/// The pointer compression region, which contains most V8 objects, and inside
/// of which compressed (32-bit) pointers are used, is located at the start of
/// the sandbox. The remainder of the sandbox is mostly used for memory
/// buffers, in particular ArrayBuffer backing stores and WASM memory cages.
///
/// As the embedder is responsible for providing ArrayBuffer allocators, V8
/// exposes the virtual address space backing the sandbox to the embedder.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sandbox {
    pub base_: usize,
    pub end_: usize,
    pub size_: usize,
    /// Base and size of the virtual memory reservation backing this sandbox.
    /// These can be different from the sandbox base and size due to guard regions
    /// or when a partially-reserved sandbox is used.
    pub reservation_base_: usize,
    pub reservation_size_: usize,
    pub initialized_: bool,
    pub trap_handler_initialized_: bool,
    /// The virtual address subspace backing the sandbox.
    pub address_space_: unique_ptr_VirtualAddressSpace,
    /// The page allocator instance for this sandbox.
    pub sandbox_page_allocator_: shared_ptr<PageAllocator, *mut PageAllocator>,
    /// An allocator that can be used to allocate in-sandbox memory.
    pub in_sandbox_allocator_: shared_ptr<Allocator, *mut Allocator>,
    /// Constant objects inside this sandbox.
    pub constants_: Sandbox_SandboxedPointerConstants,
    /// Besides the address space reservation for the sandbox, the first four
    /// gigabytes of the virtual address space may be reserved by the
    /// platform/allocator as an inaccessible zero segment. This for example
    /// mitigates Smi<->HeapObject confusion bugs in which we treat a Smi value as
    /// a pointer and access it.
    pub has_zero_segment_: bool,
}

impl rt::Destroy for Sandbox {
    #[inline(always)]
    unsafe fn destroy(this: *mut Sandbox) { Sandbox::dtor(this) }
}

impl Sandbox {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<Allocator, *mut Allocator>::dtor(&raw mut (*this).in_sandbox_allocator_);
        shared_ptr::<PageAllocator, *mut PageAllocator>::dtor(&raw mut (*this).sandbox_page_allocator_);
        unique_ptr_VirtualAddressSpace::__Cr_dtor_1d2df(&raw mut (*this).address_space_);
    }

    // +-  ~~~  -+----------------------------------------  ~~~  -+-  ~~~  -+
    // |  32 GB  |                 (Ideally) 1 TB                 |  32 GB  |
    // |         |                                                |         |
    // | Guard   |      4 GB      :  ArrayBuffer backing stores,  | Guard   |
    // | Region  |    V8 Heap     :  WASM memory buffers, and     | Region  |
    // | (front) |     Region     :  any other sandboxed objects. | (back)  |
    // +-  ~~~  -+----------------+-----------------------  ~~~  -+-  ~~~  -+
    //           ^                                                ^
    //           base                                             end
    //           < - - - - - - - - - - - size - - - - - - - - - - >
    // < - - - - - - - - - - - - - reservation_size - - - - - - - - - - - - >

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base_: kNullAddress,
            end_: kNullAddress,
            size_: 0,
            reservation_base_: kNullAddress,
            reservation_size_: 0,
            initialized_: false,
            trap_handler_initialized_: false,
            address_space_: unique_ptr_VirtualAddressSpace::new_157(),
            sandbox_page_allocator_: shared_ptr::<PageAllocator, *mut PageAllocator>::__Cr_new_2f63b(),
            in_sandbox_allocator_: shared_ptr::<Allocator, *mut Allocator>::__Cr_new_2f63b(),
            constants_: Sandbox_SandboxedPointerConstants::new(),
            has_zero_segment_: false,
        }
    }
}

/// The name for the virtual address space reservation backing the sandbox.
pub static Sandbox_kSandboxAddressSpaceName: rt::Const<*const i8> = rt::Const::new(c"v8-sandbox".as_ptr());

impl Sandbox {
    // A heuristic used by the sandbox crash filter to identify crashes on
    // unaddressable accesses (e.g. on ARM64). Note that this is only a testing
    // heuristic and does not reflect the actual virtual address space size,
    // which is determined dynamically during sandbox initialization.

    pub const kMaxVirtualAddressBitsForCrashFilter: i32 = 57;

    /// *
    /// Returns true if this sandbox has been initialized successfully.
    #[inline]
    pub unsafe fn is_initialized(this: *const Self) -> bool { (*this).initialized_ }

    /// *
    /// Returns true if this sandbox is a partially-reserved sandbox.
    ///
    /// A partially-reserved sandbox is backed by a virtual address space
    /// reservation that is smaller than its size. It also does not have guard
    /// regions surrounding it. A partially-reserved sandbox is usually created if
    /// not enough virtual address space could be reserved for the sandbox during
    /// initialization. In such a configuration, unrelated memory mappings may end
    /// up inside the sandbox, which affects its security properties.
    #[inline]
    pub unsafe fn is_partially_reserved(this: *const Self) -> bool { (*this).reservation_size_ < (*this).size_ }

    /// *
    /// Returns true if the first four GB of the address space are inaccessible.
    ///
    /// During initialization, the sandbox checks whether the platform/allocator
    /// has reserved an inaccessible zero segment covering the first four GB of the
    /// address space. This is useful to mitigate Smi<->HeapObject confusion
    /// issues, in which a (32-bit) Smi is treated as a pointer and dereferenced.
    #[inline]
    pub unsafe fn has_zero_segment(this: *const Self) -> bool { (*this).has_zero_segment_ }

    /// *
    /// The base address of the sandbox.
    ///
    /// This is the start of the address space region that is directly addressable
    /// by V8. In practice, this means the start of the part of the sandbox
    /// address space between the surrounding guard regions.
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).base_ }

    /// *
    /// The address right after the end of the sandbox.
    ///
    /// This is equal to |base| + |size|.
    #[inline]
    pub unsafe fn end(this: *const Self) -> usize { (*this).end_ }

    /// *
    /// The size of the sandbox in bytes.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }

    /// *
    /// The size of the virtual address space reservation backing the sandbox.
    ///
    /// This can be larger than |size| as it contains the surrounding guard
    /// regions as well, or can be smaller than |size| in the case of a
    /// partially-reserved sandbox.
    #[inline]
    pub unsafe fn reservation_size(this: *const Self) -> usize { (*this).reservation_size_ }

    /// *
    /// The virtual address subspace backing this sandbox.
    ///
    /// This can be used to allocate and manage memory pages inside the sandbox.
    #[inline]
    pub unsafe fn address_space(this: *const Self) -> *mut VirtualAddressSpace { (*this).address_space_.get() }

    /// *
    /// Returns a PageAllocator instance that allocates pages inside the sandbox.
    #[inline]
    pub unsafe fn page_allocator(this: *const Self) -> *mut PageAllocator { (*this).sandbox_page_allocator_.get() }

    /// *
    /// Returns a PageAllocator weak pointer instance that allocates pages inside
    /// the sandbox. This version is for BackingStores that can outlive sandbox.
    #[inline]
    pub unsafe fn page_allocator_weak(this: *const Self) -> weak_ptr<PageAllocator> {
        weak_ptr::<PageAllocator>::new_T_1172((*this).sandbox_page_allocator_)
    }

    /// *
    /// Returns true if the given address lies within the sandbox address space.
    #[inline]
    pub unsafe fn Contains(this: *const Self, addr: usize) -> bool {
        IsInHalfOpenRange_usize_usize(addr, (*this).base_, (*this).base_.wrapping_add((*this).size_))
    }

    /// *
    /// Returns true if the given pointer points into the sandbox address space.
    #[inline]
    pub unsafe fn Contains_void_ptr(this: *const Self, ptr: *mut rt::c_void) -> bool {
        Self::Contains(this, ptr as usize)
    }

    /// *
    /// Returns true if the given address lies within the sandbox reservation.
    ///
    /// This is a variant of Contains that checks whether the address lies within
    /// the virtual address space reserved for the sandbox. In the case of a
    /// fully-reserved sandbox (the default) this is essentially the same as
    /// Contains but also includes the guard region. In the case of a
    /// partially-reserved sandbox, this will only test against the address region
    /// that was actually reserved.
    /// This can be useful when checking that objects are *not* located within the
    /// sandbox, as in the case of a partially-reserved sandbox, they may still
    /// end up in the unreserved part.
    #[inline]
    pub unsafe fn ReservationContains(this: *const Self, addr: usize) -> bool {
        IsInHalfOpenRange_usize_usize(
            addr,
            (*this).reservation_base_,
            (*this).reservation_base_.wrapping_add((*this).reservation_size_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Sandbox_SandboxedPointerConstants {
    pub empty_backing_store_buffer_: usize,
}

impl Sandbox_SandboxedPointerConstants {
    #[inline]
    pub unsafe fn new() -> Self { Self { empty_backing_store_buffer_: 0 } }

    #[inline]
    pub unsafe fn empty_backing_store_buffer(self) -> usize { self.empty_backing_store_buffer_ }

    #[inline]
    pub unsafe fn empty_backing_store_buffer_address(this: *const Self) -> usize {
        &raw const (*this).empty_backing_store_buffer_ as usize
    }

    #[inline]
    pub unsafe fn set_empty_backing_store_buffer(this: *mut Self, value: usize) {
        (*this).empty_backing_store_buffer_ = value;
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) { (*this).empty_backing_store_buffer_ = 0; }
}

impl Sandbox {
    #[inline]
    pub unsafe fn constants(this: *const Self) -> *const Sandbox_SandboxedPointerConstants {
        &raw const (*this).constants_
    }

    #[inline]
    pub unsafe fn base_address(this: *const Self) -> usize { &raw const (*this).base_ as usize }

    #[inline]
    pub unsafe fn end_address(this: *const Self) -> usize { &raw const (*this).end_ as usize }

    #[inline]
    pub unsafe fn current() -> *mut Self { Self::GetDefault() }

    #[inline(always)]
    pub unsafe fn GetDefault() -> *mut Self { *Sandbox_default_sandbox_.p() }

    /// Allocator that can be used for in-sandbox allocations. The sandbox will
    /// provide a default allocator which can be overridden with
    /// `set_in_sandbox_allocator()`.
    #[inline]
    pub unsafe fn in_sandbox_allocator(this: *mut Self) -> *mut Allocator { (*this).in_sandbox_allocator_.get() }
}

/// Helper function that can be used to ensure that certain objects are not
/// located inside the sandbox. Typically used for trusted objects.
/// Returns true when the sandbox is disabled, or when the sandbox is partially
/// reserved and the address is outside the reservation.
#[inline(always)]
pub unsafe fn OutsideSandbox(address: usize) -> bool {
    let sandbox = Sandbox::current();
    // Use ReservationContains (instead of just Contains) to correctly handle the
    // case of partially-reserved sandboxes.
    !Sandbox::ReservationContains(sandbox, address)
}

#[inline(always)]
pub unsafe fn EmptyBackingStoreBuffer() -> *mut rt::c_void {
    (*Sandbox::constants(Sandbox::current())).empty_backing_store_buffer() as *mut rt::c_void
}

/// Hardware address tagging features on x64 (such as Intel LAM or AMD UAI)
/// mask out upper pointer bits during memory accesses. Returns true if the OS
/// untag mask does not clash with the given tagging mask.
#[inline(always)]
pub unsafe fn IsTaggingMaskCompatible(mask: usize) -> bool { (OS::GetAddressUntagMask() & mask) == mask }
