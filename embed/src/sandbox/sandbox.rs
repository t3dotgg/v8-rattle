// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandbox.cc, src/sandbox/sandbox.h
// What libv8.so has in another form than src/sandbox/sandbox.rs, or alone.

use super::*;
use crate::include::v8_platform::{PlatformVtable, VirtualAddressSpaceVtable};

impl Sandbox {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<Allocator>>::destroy(&raw mut (*this).in_sandbox_allocator);
        <shared_ptr<PageAllocator>>::destroy(&raw mut (*this).sandbox_page_allocator);
        unique_ptr::<VirtualAddressSpace, default_delete<VirtualAddressSpace>>::destroy_virtual_address_space(
            &raw mut (*this).address_space,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultInSandboxAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut DefaultInSandboxAllocator),
    pub delete: unsafe extern "C" fn(*mut DefaultInSandboxAllocator),
    pub allocate: unsafe extern "C" fn(*mut DefaultInSandboxAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe extern "C" fn(*mut DefaultInSandboxAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized_or_crash: unsafe extern "C" fn(*mut DefaultInSandboxAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut DefaultInSandboxAllocator, *mut rt::c_void),
}

unsafe extern "C" fn default_in_sandbox_allocator_vtable_destroy(p0: *mut DefaultInSandboxAllocator) {
    DefaultInSandboxAllocator::destroy(p0)
}

unsafe extern "C" fn default_in_sandbox_allocator_vtable_delete(p0: *mut DefaultInSandboxAllocator) {
    DefaultInSandboxAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn default_in_sandbox_allocator_vtable_allocate(
    p0: *mut DefaultInSandboxAllocator,
    p1: usize,
) -> *mut rt::c_void {
    DefaultInSandboxAllocator::allocate(p0, p1)
}

unsafe extern "C" fn default_in_sandbox_allocator_vtable_allocate_uninitialized(
    p0: *mut DefaultInSandboxAllocator,
    p1: usize,
) -> *mut rt::c_void {
    DefaultInSandboxAllocator::allocate_uninitialized(p0, p1)
}

unsafe extern "C" fn default_in_sandbox_allocator_vtable_allocate_uninitialized_or_crash(
    p0: *mut DefaultInSandboxAllocator,
    p1: usize,
) -> *mut rt::c_void {
    DefaultInSandboxAllocator::allocate_uninitialized_or_crash(p0, p1)
}

unsafe extern "C" fn default_in_sandbox_allocator_vtable_free(p0: *mut DefaultInSandboxAllocator, p1: *mut rt::c_void) {
    DefaultInSandboxAllocator::free(p0, p1)
}

pub static DEFAULT_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<DefaultInSandboxAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultInSandboxAllocatorVtable {
            destroy: default_in_sandbox_allocator_vtable_destroy,
            delete: default_in_sandbox_allocator_vtable_delete,
            allocate: default_in_sandbox_allocator_vtable_allocate,
            allocate_uninitialized: default_in_sandbox_allocator_vtable_allocate_uninitialized,
            allocate_uninitialized_or_crash: default_in_sandbox_allocator_vtable_allocate_uninitialized_or_crash,
            free: default_in_sandbox_allocator_vtable_free,
        },
    },));

impl DefaultInSandboxAllocator {
    #[inline(never)]
    pub unsafe fn lazy_initialize(this: *mut Self) {
        check!(Sandbox::is_initialized((*this).sandbox), c"sandbox_->is_initialized()");
        let max_backing_memory_size = (16 * GB as u64) as usize;
        let min_backing_memory_size = (1 * GB as u64) as usize;
        let mut backing_memory_size = max_backing_memory_size;
        let mut backing_memory_base: usize = 0;
        while backing_memory_base == 0 && backing_memory_size >= min_backing_memory_size {
            let object = Sandbox::address_space((*this).sandbox);
            backing_memory_base = ((**(object as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
                object,
                VirtualAddressSpace::NO_HINT,
                backing_memory_size,
                Self::CHUNK_SIZE,
                PagePermissions::NoAccess as i32,
            );
            if backing_memory_base == 0 {
                backing_memory_size /= 2;
            }
        }
        if backing_memory_base == 0 {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Could not reserve backing memory for ArrayBufferAllocators".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        unique_ptr::<RegionAllocator, default_delete<RegionAllocator>>::assign_move_unique_ptr(
            &raw mut (*this).region_alloc,
            &mut rt::scoped(make_unique_region_allocator(
                backing_memory_base,
                backing_memory_size,
                Self::ALLOCATION_GRANULARITY,
            ))
            .0,
        );
        (*this).end_of_accessible_region = RegionAllocator::begin((*this).region_alloc.arrow());
    }

    pub unsafe fn destroy(this: *mut Self) {
        // The sandbox may already have been torn down, in which case there's no
        // need to free any memory.
        if Self::is_initialized(this) && Sandbox::is_initialized((*this).sandbox) {
            let object = Sandbox::address_space((*this).sandbox);
            ((**(object as *const *const VirtualAddressSpaceVtable)).free_pages)(
                object,
                RegionAllocator::begin((*this).region_alloc.arrow()),
                RegionAllocator::size((*this).region_alloc.arrow()),
            );
        }
        (*this).sandbox = std::ptr::null_mut::<Sandbox>();
        unique_ptr::<RegionAllocator, default_delete<RegionAllocator>>::reset::<()>(
            &raw mut (*this).region_alloc,
            std::ptr::null_mut::<RegionAllocator>(),
        );
        Mutex::destroy(&raw mut (*this).mutex);
        unique_ptr::<RegionAllocator, default_delete<RegionAllocator>>::destroy_2::<()>(&raw mut (*this).region_alloc);
        Allocator::destroy(this as *mut Allocator);
    }
}

impl DefaultInSandboxAllocator {
    pub unsafe fn allocate(this: *mut Self, mut length: usize) -> *mut rt::c_void {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if !Self::is_initialized(this) {
            Self::lazy_initialize(this);
        }
        length = round_up_usize(length, Self::ALLOCATION_GRANULARITY as isize);
        let region =
            RegionAllocator::allocate_region((*this).region_alloc.arrow(), length, AllocationStrategy::FirstFit);
        if region == RegionAllocator::ALLOCATION_FAILURE {
            return std::ptr::null_mut::<rt::c_void>();
        }
        // Check if the memory is inside the accessible region. If not, grow it.
        let end = region.wrapping_add(length);
        let mut length_to_memset = length;
        if end > (*this).end_of_accessible_region {
            let new_end_of_accessible_region = round_up_usize(end, Self::CHUNK_SIZE as isize);
            let size = new_end_of_accessible_region.wrapping_sub((*this).end_of_accessible_region);
            let object = Sandbox::address_space((*this).sandbox);
            if !((**(object as *const *const VirtualAddressSpaceVtable)).set_page_permissions)(
                object,
                (*this).end_of_accessible_region,
                size,
                PagePermissions::ReadWrite as i32,
            ) {
                if RegionAllocator::free_region(
                    (*this).region_alloc.arrow(),
                    region,
                    std::ptr::null_mut::<AddressRegion>(),
                ) == 0
                {
                    V8::fatal_process_out_of_memory(
                        std::ptr::null_mut::<Isolate>(),
                        c"SandboxedArrayBufferAllocator::Allocate()".as_ptr(),
                        NO_OOM_DETAILS.p(),
                    );
                }
                return std::ptr::null_mut::<rt::c_void>();
            }
            // The pages that were inaccessible are guaranteed to be zeroed, so only
            // memset until the previous end of the accessible region.
            length_to_memset = (*this).end_of_accessible_region.wrapping_sub(region);
            (*this).end_of_accessible_region = new_end_of_accessible_region;
        }
        let mem = region as *mut rt::c_void;
        rt::memset(mem, 0i32, length_to_memset);
        mem
    }

    pub unsafe fn allocate_uninitialized_or_crash(this: *mut Self, mut length: usize) -> *mut rt::c_void {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if !Self::is_initialized(this) {
            Self::lazy_initialize(this);
        }
        length = round_up_usize(length, Self::ALLOCATION_GRANULARITY as isize);
        let region =
            RegionAllocator::allocate_region((*this).region_alloc.arrow(), length, AllocationStrategy::FirstFit);
        if region == RegionAllocator::ALLOCATION_FAILURE {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"SandboxedArrayBufferAllocator::AllocateUninitializedOrCrash()".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        // Check if the memory is inside the accessible region. If not, grow it.
        let end = region.wrapping_add(length);
        if end > (*this).end_of_accessible_region {
            let new_end_of_accessible_region = round_up_usize(end, Self::CHUNK_SIZE as isize);
            let size = new_end_of_accessible_region.wrapping_sub((*this).end_of_accessible_region);
            let object = Sandbox::address_space((*this).sandbox);
            if !((**(object as *const *const VirtualAddressSpaceVtable)).set_page_permissions)(
                object,
                (*this).end_of_accessible_region,
                size,
                PagePermissions::ReadWrite as i32,
            ) {
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"SandboxedArrayBufferAllocator::AllocateUninitializedOrCrash()".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            (*this).end_of_accessible_region = new_end_of_accessible_region;
        }
        region as *mut rt::c_void
    }

    pub unsafe fn free(this: *mut Self, data: *mut rt::c_void) {
        if data.is_null() {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        check!(Self::is_initialized(this), c"is_initialized()");
        let address = data as usize;
        let mut free_region = AddressRegion::new();
        let size = RegionAllocator::free_region((*this).region_alloc.arrow(), address, &raw mut free_region);
        if size == 0 {
            return;
        }
        // Return the memory of chunks that are now entirely free to the OS.
        if free_region.end() == RegionAllocator::end((*this).region_alloc.arrow())
            && free_region.begin() <= (*this).end_of_accessible_region.wrapping_sub(Self::CHUNK_SIZE)
        {
            // The free region reaches the end of the backing memory: shrink the
            // accessible region.
            let new_end_of_accessible_region = round_up_usize(free_region.begin(), Self::CHUNK_SIZE as isize);
            let size_to_decommit = (*this).end_of_accessible_region.wrapping_sub(new_end_of_accessible_region);
            let object = Sandbox::address_space((*this).sandbox);
            if !((**(object as *const *const VirtualAddressSpaceVtable)).decommit_pages)(
                object,
                new_end_of_accessible_region,
                size_to_decommit,
            ) {
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"SandboxedArrayBufferAllocator()".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            (*this).end_of_accessible_region = new_end_of_accessible_region;
        } else {
            // Discard the pages; they stay accessible. Only chunks overlapping the
            // freed region can have become entirely free: the rest of |free_region|
            // was free before and was discarded when it became free.
            let chunk_start = round_up_usize(free_region.begin(), Self::CHUNK_SIZE as isize)
                .max(round_down_usize(address, Self::CHUNK_SIZE as isize));
            let chunk_end = round_down_usize(free_region.end(), Self::CHUNK_SIZE as isize)
                .min(round_up_usize(address.wrapping_add(size), Self::CHUNK_SIZE as isize));
            if chunk_start < chunk_end
                && !{
                    let object = Sandbox::address_space((*this).sandbox);
                    ((**(object as *const *const VirtualAddressSpaceVtable)).discard_system_pages)(
                        object,
                        chunk_start,
                        chunk_end.wrapping_sub(chunk_start),
                    )
                }
            {
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"SandboxedArrayBufferAllocator()".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
        }
    }
}

impl Sandbox {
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
    pub unsafe fn initialize(this: *mut Self, platform: *mut Platform, vas: *mut VirtualAddressSpace) {
        // Take the size of the virtual address space into account when determining
        // the size of the address space reservation backing the sandbox. For
        // example, if we only have a 40-bit address space, split evenly between
        // userspace and kernel, then userspace can only address 512GB and so we use
        // a quarter of that, 128GB, as maximum reservation size.
        let address_space_limit = determine_address_space_limit();
        // Note: this is technically the maximum reservation size excluding the guard
        // regions (which are not created for partially-reserved sandboxes).
        let mut max_reservation_size = address_space_limit / 4;
        // In any case, the sandbox should be smaller than our address space since we
        // otherwise wouldn't always be able to allocate objects inside of it.
        let _cmp = cmp_lt_impl_usize(SANDBOX_SIZE, address_space_limit);
        rt::check!(_cmp, v8_fatal, c"kSandboxSize < address_space_limit");
        if !((**(vas as *const *const VirtualAddressSpaceVtable)).can_allocate_subspaces)(vas) {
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
            max_reservation_size = SANDBOX_MINIMUM_RESERVATION_SIZE;
        }
        // If the maximum reservation size is less than the size of the sandbox, we
        // can only create a partially-reserved sandbox.
        let mut reservation_size = SANDBOX_SIZE.min(max_reservation_size);
        let mut success: bool = if reservation_size < SANDBOX_SIZE {
            Self::initialize_as_partially_reserved_sandbox(this, platform, vas, SANDBOX_SIZE, reservation_size)
        } else {
            let use_guard_regions = true;
            Self::initialize_with_size(this, platform, vas, SANDBOX_SIZE, use_guard_regions)
        };
        // Fall back to creating a (smaller) partially reserved sandbox.
        while !success && reservation_size > SANDBOX_MINIMUM_RESERVATION_SIZE {
            reservation_size /= 2;
            success =
                Self::initialize_as_partially_reserved_sandbox(this, platform, vas, SANDBOX_SIZE, reservation_size);
        }
        if !success {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Failed to reserve the virtual address space for the V8 sandbox".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        check!(
            is_tagging_mask_compatible(CODE_ENTRYPOINT_TAG_MASK),
            c"IsTaggingMaskCompatible(kCodeEntrypointTagMask)"
        );
        if V8_FLAGS.sandbox_prohibit_insecure_mode.to_bool() {
            if Self::is_partially_reserved(this) || !Self::has_zero_segment(this) {
                V8::fatal_process_out_of_memory(std::ptr::null_mut::<Isolate>(), c"Failed to initialize sandbox in a secure mode which is required by --sandbox_prohibit_insecure_mode.".as_ptr(), NO_OOM_DETAILS.p());
            }
        }
        if register_v8_sandbox(Self::base(this), Self::size(this)) {
            (*this).trap_handler_initialized = true;
        } else {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Failed to allocate sandbox record for trap handling.".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
    }

    /// We allow tests to disable the guard regions around the sandbox. This is
    /// useful for example for tests like the SequentialUnmapperTest which track
    /// page allocations and so would incur a large overhead from the guard
    /// regions. The provided virtual address space must be able to allocate
    /// subspaces. The size must be a multiple of the allocation granularity of the
    /// virtual memory space.
    pub unsafe fn initialize_with_size(
        this: *mut Self,
        platform: *mut Platform,
        vas: *mut VirtualAddressSpace,
        size: usize,
        use_guard_regions: bool,
    ) -> bool {
        check!(!(*this).initialized, c"!initialized_");
        check!(is_power_of_two_usize(size), c"base::bits::IsPowerOfTwo(size)");
        check!(
            ((**(vas as *const *const VirtualAddressSpaceVtable)).can_allocate_subspaces)(vas),
            c"vas->CanAllocateSubspaces()"
        );
        let mut reservation_size = size;
        let mut true_reservation_size = size;
        if use_guard_regions {
            reservation_size = reservation_size.wrapping_add(2 * SANDBOX_GUARD_REGION_SIZE);
            true_reservation_size = reservation_size.wrapping_add(ADDITIONAL_TRAILING_GUARD_REGION_SIZE);
        }
        let hint = round_down_usize(
            ((**(vas as *const *const VirtualAddressSpaceVtable)).random_page_address)(vas),
            SANDBOX_ALIGNMENT as isize,
        );
        // There should be no executable pages mapped inside the sandbox since
        // those could be corrupted by an attacker and therefore pose a security
        // risk. Furthermore, allowing executable mappings in the sandbox requires
        // MAP_JIT on macOS, which causes fork() to become excessively slow
        // (multiple seconds or even minutes for a 1TB sandbox on macOS 12.X), in
        // turn causing tests to time out. As such, the maximum page permission
        // inside the sandbox should be read + write.
        let sandbox_max_permissions = PagePermissions::ReadWrite;
        // When sandbox hardware support is available and active, the sandbox address
        // space uses a dedicated memory protection key.
        let sandbox_pkey = optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        unique_ptr::<VirtualAddressSpace, default_delete<VirtualAddressSpace>>::assign_move_virtual_address_space(
            &raw mut (*this).address_space,
            &mut rt::scoped(rt::same_bytes::<_, unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>>(
                ((**(vas as *const *const VirtualAddressSpaceVtable)).allocate_subspace)(
                    vas,
                    hint,
                    true_reservation_size,
                    SANDBOX_ALIGNMENT,
                    sandbox_max_permissions as i32,
                    rt::same_bytes(sandbox_pkey),
                    rt::same_bytes(PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)),
                ),
            ))
            .0,
        );
        if !(*this).address_space.to_bool() {
            return false;
        }
        let object = (*this).address_space.arrow();
        ((**(object as *const *const VirtualAddressSpaceVtable)).set_name)(
            object,
            &rt::scoped(string::with_s(*SANDBOX_ADDRESS_SPACE_NAME.p(), rt::zeroed!(allocator<i8>))).0,
        );
        exclude_reservation_from_core_dump(
            VirtualAddressSpace::base((*this).address_space.arrow()),
            VirtualAddressSpace::size((*this).address_space.arrow()),
        );
        (*this).reservation_base = VirtualAddressSpace::base((*this).address_space.arrow());
        (*this).base =
            (*this).reservation_base.wrapping_add(if use_guard_regions { SANDBOX_GUARD_REGION_SIZE } else { 0 });
        (*this).size = size;
        (*this).end = (*this).base.wrapping_add((*this).size);
        (*this).reservation_size = reservation_size;
        <shared_ptr<PageAllocator>>::assign_unique_ptr_virtual_address_space_page_allocator(
            &raw mut (*this).sandbox_page_allocator,
            &mut rt::scoped(make_unique_virtual_address_space_page_allocator((*this).address_space.get())).0,
        );
        <shared_ptr<Allocator>>::assign_shared_ptr::<DefaultInSandboxAllocator>(
            &raw mut (*this).in_sandbox_allocator,
            &mut rt::scoped(make_shared::<*mut Self, DefaultInSandboxAllocator, *mut Self>(this)).0,
        );
        if use_guard_regions {
            let front = (*this).reservation_base;
            let back = (*this).end;
            // These must succeed since nothing was allocated in the subspace yet.
            let object_2 = (*this).address_space.arrow();
            rt::check!(
                ((**(object_2 as *const *const VirtualAddressSpaceVtable)).allocate_guard_region)(
                    object_2,
                    front,
                    SANDBOX_GUARD_REGION_SIZE
                ),
                v8_fatal,
                c"address_space_->AllocateGuardRegion(front, kSandboxGuardRegionSize)"
            );
            let object_3 = (*this).address_space.arrow();
            rt::check!(((**(object_3 as *const *const VirtualAddressSpaceVtable)).allocate_guard_region)(object_3, back, SANDBOX_GUARD_REGION_SIZE + ADDITIONAL_TRAILING_GUARD_REGION_SIZE), v8_fatal, c"address_space_->AllocateGuardRegion( back, kSandboxGuardRegionSize + kAdditionalTrailingGuardRegionSize)");
        }
        (*this).initialized = true;
        Self::finish_initialization(this, platform);
        true
    }

    /// Used when reserving virtual memory is too expensive. A partially reserved
    /// sandbox does not reserve all of its virtual memory and so doesn't have the
    /// desired security properties as unrelated mappings could end up inside of
    /// it and be corrupted. The size and size_to_reserve parameters must be
    /// multiples of the allocation granularity of the virtual address space.
    pub unsafe fn initialize_as_partially_reserved_sandbox(
        this: *mut Self,
        platform: *mut Platform,
        vas: *mut VirtualAddressSpace,
        size: usize,
        size_to_reserve: usize,
    ) -> bool {
        check!(!(*this).initialized, c"!initialized_");
        check!(is_power_of_two_usize(size), c"base::bits::IsPowerOfTwo(size)");
        check!(is_power_of_two_usize(size_to_reserve), c"base::bits::IsPowerOfTwo(size_to_reserve)");
        check_lt_3!(size_to_reserve, size, c"size_to_reserve < size");
        // Use a custom random number generator here to ensure that we get uniformly
        // distributed random numbers. We figure out the available address space
        // ourselves, and so are potentially better positioned to determine a good
        // base address for the sandbox than the embedder.
        rt::local!(rng = RandomNumberGenerator::construct());
        if V8_FLAGS.random_seed.to_i32() != 0 {
            RandomNumberGenerator::set_seed(rng, V8_FLAGS.random_seed.to_i32() as isize);
        }
        // We try to ensure that base + size is still (mostly) within the process'
        // address space, even though we only reserve a fraction of the memory. For
        // that, we attempt to map the sandbox into the first half of the usable
        // address space. This keeps the implementation simple and should, In any
        // realistic scenario, leave plenty of space after the actual reservation.
        let address_space_end = determine_address_space_limit();
        let highest_allowed_address = address_space_end / 2;
        let max_attempts: i32 = 10;
        let mut i: i32 = 1;
        while i <= max_attempts {
            let mut hint: usize = rt::rem(RandomNumberGenerator::next_int64(rng) as usize, highest_allowed_address);
            hint = round_down_usize(hint, SANDBOX_ALIGNMENT as isize);
            (*this).reservation_base = ((**(vas as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
                vas,
                hint,
                size_to_reserve,
                SANDBOX_ALIGNMENT,
                PagePermissions::NoAccess as i32,
            );
            if (*this).reservation_base == 0 {
                return false;
            }
            // Take this base if it meets the requirements or if this is the last
            // attempt.
            if (*this).reservation_base <= highest_allowed_address || i == max_attempts {
                break;
            }
            // Can't use this base, so free the reservation and try again
            ((**(vas as *const *const VirtualAddressSpaceVtable)).free_pages)(
                vas,
                (*this).reservation_base,
                size_to_reserve,
            );
            (*this).reservation_base = NULL_ADDRESS;
            i += 1;
        }
        (*this).base = (*this).reservation_base;
        (*this).size = size;
        (*this).end = (*this).base.wrapping_add((*this).size);
        (*this).reservation_size = size_to_reserve;
        (*this).initialized = true;
        exclude_reservation_from_core_dump((*this).reservation_base, (*this).reservation_size);
        unique_ptr::<VirtualAddressSpace, default_delete<VirtualAddressSpace>>::assign_emulated_virtual_address_subspace(&raw mut (*this).address_space, &mut rt::scoped(make_unique_emulated_virtual_address_subspace(vas, (*this).reservation_base, (*this).reservation_size, (*this).size)).0);
        <shared_ptr<PageAllocator>>::assign_unique_ptr_virtual_address_space_page_allocator(
            &raw mut (*this).sandbox_page_allocator,
            &mut rt::scoped(make_unique_virtual_address_space_page_allocator((*this).address_space.get())).0,
        );
        <shared_ptr<Allocator>>::assign_shared_ptr::<DefaultInSandboxAllocator>(
            &raw mut (*this).in_sandbox_allocator,
            &mut rt::scoped(make_shared::<*mut Self, DefaultInSandboxAllocator, *mut Self>(this)).0,
        );
        Self::finish_initialization(this, platform);
        true
    }

    /// Performs final initialization steps after the sandbox address space has
    /// been initialized. Called from the two Initialize variants above.
    pub unsafe fn finish_initialization(this: *mut Self, platform: *mut Platform) {
        // Check whether the first 4GB of the process' address space (plus padding for
        // JS/Wasm object field accesses) are reserved. This mitigates Smi/i31ref
        // confusion bugs in which we end up treating a 32-bit value as a pointer.
        (*this).has_zero_segment =
            ((**(platform as *const *const PlatformVtable)).get_zero_segment_size)(platform) >= MIN_ZERO_SEGMENT_SIZE;
        // Reserve the last page in the sandbox. This way, we can place inaccessible
        // "objects" (e.g. the empty backing store buffer) there that are guaranteed
        // to cause a fault on any accidental access.
        // Further, this also prevents the accidental construction of invalid
        // SandboxedPointers: if an ArrayBuffer is placed right at the end of the
        // sandbox, an ArrayBufferView could be constructed with byteLength=0 and
        // offset=buffer.byteLength, which would lead to a pointer that points just
        // outside of the sandbox.
        let allocation_granularity = VirtualAddressSpace::allocation_granularity((*this).address_space.arrow());
        let object = (*this).address_space.arrow();
        let success: bool = ((**(object as *const *const VirtualAddressSpaceVtable)).allocate_guard_region)(
            object,
            (*this).end.wrapping_sub(allocation_granularity),
            allocation_granularity,
        );
        // If the sandbox is partially-reserved, this operation may fail, for example
        // if the last page is outside of the mappable address space of the process.
        check!(success || Self::is_partially_reserved(this), c"success || is_partially_reserved()");
        Self::initialize_constants(this);
    }

    /// Tear down this sandbox.
    ///
    /// This will free the virtual address subspace backing this sandbox.
    pub unsafe fn tear_down(this: *mut Self) {
        if (*this).initialized {
            if (*this).trap_handler_initialized {
                unregister_v8_sandbox(Self::base(this), Self::size(this));
                (*this).trap_handler_initialized = false;
            }
            // This could be an allocator passed over the API. Destroy it with
            // everything else still being intact.
            <shared_ptr<Allocator>>::reset(&raw mut (*this).in_sandbox_allocator);
            // This destroys the sub space and frees the underlying reservation.
            unique_ptr::<VirtualAddressSpace, default_delete<VirtualAddressSpace>>::reset_virtual_address_space(
                &raw mut (*this).address_space,
                std::ptr::null_mut::<VirtualAddressSpace>(),
            );
            <shared_ptr<PageAllocator>>::reset(&raw mut (*this).sandbox_page_allocator);
            (*this).base = NULL_ADDRESS;
            (*this).end = NULL_ADDRESS;
            (*this).size = 0;
            (*this).reservation_base = NULL_ADDRESS;
            (*this).reservation_size = 0;
            (*this).initialized = false;
            (*this).has_zero_segment = false;
            SandboxedPointerConstants::reset(&raw mut (*this).constants);
        }
    }
}
