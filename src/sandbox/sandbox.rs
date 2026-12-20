// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/sandbox.cc, src/sandbox/sandbox.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::fast::scope::New;
use crate::imports::madvise;
use crate::include::v8_internal::{
    ADDITIONAL_TRAILING_GUARD_REGION_SIZE, GB, MB, NULL_ADDRESS, SANDBOX_ALIGNMENT, SANDBOX_GUARD_REGION_SIZE,
    SANDBOX_MINIMUM_RESERVATION_SIZE, SANDBOX_SIZE,
};
use crate::include::v8_platform::{
    Allocator, PageAllocator, PagePermissions, Platform, PlatformVtable, SharedMemoryHandle, VirtualAddressSpace,
    VirtualAddressSpaceVtable,
};
use crate::lib::memory::{
    UniquePtrRegionAllocator, UniquePtrVirtualAddressSpace, allocator, default_delete, make_shared, shared_ptr,
    weak_ptr,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::basic_string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bits::is_power_of_two_usize;
use crate::src::base::bounds::is_in_half_open_range_usize;
use crate::src::base::cpu::cpu::CPU;
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, check_lt_3, cmp_lt_impl_usize, fatal, v8_fatal};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::region_allocator::{AllocationStrategy, RegionAllocator};
use crate::src::base::sys_info::SysInfo;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::copies::base::bits::count_leading_zeros_usize;
use crate::src::copies::lib::memory::{
    make_unique_emulated_virtual_address_subspace, make_unique_region_allocator,
    make_unique_virtual_address_space_page_allocator,
};
use crate::src::d8::d8::Construct;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::code_entrypoint_tag::CODE_ENTRYPOINT_TAG_MASK;
use crate::src::sandbox::sandbox_zero_segment::MIN_ZERO_SEGMENT_SIZE;
use crate::src::trap_handler::handler_outside::{register_v8_sandbox, unregister_v8_sandbox};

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
    pub base: usize,
    pub end: usize,
    pub size: usize,
    /// Base and size of the virtual memory reservation backing this sandbox.
    /// These can be different from the sandbox base and size due to guard regions
    /// or when a partially-reserved sandbox is used.
    pub reservation_base: usize,
    pub reservation_size: usize,
    pub initialized: bool,
    pub trap_handler_initialized: bool,
    /// The virtual address subspace backing the sandbox.
    pub address_space: UniquePtrVirtualAddressSpace,
    /// The page allocator instance for this sandbox.
    pub sandbox_page_allocator: shared_ptr<PageAllocator>,
    /// An allocator that can be used to allocate in-sandbox memory.
    pub in_sandbox_allocator: shared_ptr<Allocator>,
    /// Constant objects inside this sandbox.
    pub constants: SandboxedPointerConstants,
    /// Besides the address space reservation for the sandbox, the first four
    /// gigabytes of the virtual address space may be reserved by the
    /// platform/allocator as an inaccessible zero segment. This for example
    /// mitigates Smi<->HeapObject confusion bugs in which we treat a Smi value as
    /// a pointer and access it.
    pub has_zero_segment: bool,
}

impl Sandbox {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<Allocator>>::destroy(&raw mut (*this).in_sandbox_allocator);
        <shared_ptr<PageAllocator>>::destroy(&raw mut (*this).sandbox_page_allocator);
        UniquePtrVirtualAddressSpace::destroy::<(), (), ()>(&raw mut (*this).address_space);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxedPointerConstants {
    pub empty_backing_store_buffer: usize,
}

impl SandboxedPointerConstants {
    #[inline]
    pub unsafe fn empty_backing_store_buffer(self) -> usize { self.empty_backing_store_buffer }

    #[inline]
    pub unsafe fn empty_backing_store_buffer_address(this: *const Self) -> usize {
        &raw const (*this).empty_backing_store_buffer as usize
    }

    #[inline]
    pub unsafe fn set_empty_backing_store_buffer(this: *mut Self, value: usize) {
        (*this).empty_backing_store_buffer = value;
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { (*this).empty_backing_store_buffer = 0; }
}

impl Sandbox {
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
            base: NULL_ADDRESS,
            end: NULL_ADDRESS,
            size: 0,
            reservation_base: NULL_ADDRESS,
            reservation_size: 0,
            initialized: false,
            trap_handler_initialized: false,
            address_space: UniquePtrVirtualAddressSpace::new(),
            sandbox_page_allocator: <shared_ptr<PageAllocator>>::new(),
            in_sandbox_allocator: <shared_ptr<Allocator>>::new(),
            constants: SandboxedPointerConstants::new(),
            has_zero_segment: false,
        }
    }
}

/// The name for the virtual address space reservation backing the sandbox.
pub static SANDBOX_ADDRESS_SPACE_NAME: rt::Const<*const i8> = rt::Const::new(c"v8-sandbox".as_ptr());

impl Sandbox {
    // A heuristic used by the sandbox crash filter to identify crashes on
    // unaddressable accesses (e.g. on ARM64). Note that this is only a testing
    // heuristic and does not reflect the actual virtual address space size,
    // which is determined dynamically during sandbox initialization.

    pub const MAX_VIRTUAL_ADDRESS_BITS_FOR_CRASH_FILTER: i32 = 57;

    /// *
    /// Returns true if this sandbox has been initialized successfully.
    #[inline]
    pub unsafe fn is_initialized(this: *const Self) -> bool { (*this).initialized }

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
    pub unsafe fn is_partially_reserved(this: *const Self) -> bool { (*this).reservation_size < (*this).size }

    /// *
    /// Returns true if the first four GB of the address space are inaccessible.
    ///
    /// During initialization, the sandbox checks whether the platform/allocator
    /// has reserved an inaccessible zero segment covering the first four GB of the
    /// address space. This is useful to mitigate Smi<->HeapObject confusion
    /// issues, in which a (32-bit) Smi is treated as a pointer and dereferenced.
    #[inline]
    pub unsafe fn has_zero_segment(this: *const Self) -> bool { (*this).has_zero_segment }

    /// *
    /// The base address of the sandbox.
    ///
    /// This is the start of the address space region that is directly addressable
    /// by V8. In practice, this means the start of the part of the sandbox
    /// address space between the surrounding guard regions.
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).base }

    /// *
    /// The address right after the end of the sandbox.
    ///
    /// This is equal to |base| + |size|.
    #[inline]
    pub unsafe fn end(this: *const Self) -> usize { (*this).end }

    /// *
    /// The size of the sandbox in bytes.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }

    /// *
    /// The size of the virtual address space reservation backing the sandbox.
    ///
    /// This can be larger than |size| as it contains the surrounding guard
    /// regions as well, or can be smaller than |size| in the case of a
    /// partially-reserved sandbox.
    #[inline]
    pub unsafe fn reservation_size(this: *const Self) -> usize { (*this).reservation_size }

    /// *
    /// The virtual address subspace backing this sandbox.
    ///
    /// This can be used to allocate and manage memory pages inside the sandbox.
    #[inline]
    pub unsafe fn address_space(this: *const Self) -> *mut VirtualAddressSpace { (*this).address_space.get() }

    /// *
    /// Returns a PageAllocator instance that allocates pages inside the sandbox.
    #[inline]
    pub unsafe fn page_allocator(this: *const Self) -> *mut PageAllocator { (*this).sandbox_page_allocator.get() }

    /// *
    /// Returns a PageAllocator weak pointer instance that allocates pages inside
    /// the sandbox. This version is for BackingStores that can outlive sandbox.
    #[inline]
    pub unsafe fn page_allocator_weak(this: *const Self) -> weak_ptr<PageAllocator> {
        weak_ptr::<PageAllocator>::from_shared_ptr((*this).sandbox_page_allocator)
    }

    /// *
    /// Returns true if the given address lies within the sandbox address space.
    #[inline]
    pub unsafe fn contains(this: *const Self, addr: usize) -> bool {
        is_in_half_open_range_usize(addr, (*this).base, (*this).base.wrapping_add((*this).size))
    }

    /// *
    /// Returns true if the given pointer points into the sandbox address space.
    #[inline]
    pub unsafe fn contains_void(this: *const Self, ptr: *mut rt::c_void) -> bool { Self::contains(this, ptr as usize) }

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
    pub unsafe fn reservation_contains(this: *const Self, addr: usize) -> bool {
        is_in_half_open_range_usize(
            addr,
            (*this).reservation_base,
            (*this).reservation_base.wrapping_add((*this).reservation_size),
        )
    }
}

impl SandboxedPointerConstants {
    #[inline]
    pub unsafe fn new() -> Self { Self { empty_backing_store_buffer: 0 } }
}

impl Sandbox {
    #[inline]
    pub unsafe fn constants(this: *const Self) -> *const SandboxedPointerConstants { &raw const (*this).constants }

    #[inline]
    pub unsafe fn base_address(this: *const Self) -> usize { &raw const (*this).base as usize }

    #[inline]
    pub unsafe fn end_address(this: *const Self) -> usize { &raw const (*this).end as usize }

    #[inline]
    pub unsafe fn current() -> *mut Self { Self::get_default() }

    #[inline(always)]
    pub unsafe fn get_default() -> *mut Self { *DEFAULT_SANDBOX.p() }

    /// Allocator that can be used for in-sandbox allocations. The sandbox will
    /// provide a default allocator which can be overridden with
    /// `set_in_sandbox_allocator()`.
    #[inline]
    pub unsafe fn in_sandbox_allocator(this: *mut Self) -> *mut Allocator { (*this).in_sandbox_allocator.get() }
}

impl rt::Destroy for Sandbox {
    #[inline(always)]
    unsafe fn destroy(this: *mut Sandbox) { Sandbox::destroy(this) }
}

impl New for Sandbox {
    #[inline(always)]
    unsafe fn new() -> Self { Sandbox::new() }
}

/// Helper function that can be used to ensure that certain objects are not
/// located inside the sandbox. Typically used for trusted objects.
/// Returns true when the sandbox is disabled, or when the sandbox is partially
/// reserved and the address is outside the reservation.
#[inline(always)]
pub unsafe fn outside_sandbox(address: usize) -> bool {
    let sandbox = Sandbox::current();
    // Use reservation_contains (instead of just Contains) to correctly handle the
    // case of partially-reserved sandboxes.
    !Sandbox::reservation_contains(sandbox, address)
}

#[inline(always)]
pub unsafe fn empty_backing_store_buffer() -> *mut rt::c_void {
    (*Sandbox::constants(Sandbox::current())).empty_backing_store_buffer() as *mut rt::c_void
}

/// Hardware address tagging features on x64 (such as Intel LAM or AMD UAI)
/// mask out upper pointer bits during memory accesses. Returns true if the OS
/// untag mask does not clash with the given tagging mask.
#[inline(always)]
pub unsafe fn is_tagging_mask_compatible(mask: usize) -> bool { (OS::get_address_untag_mask() & mask) == mask }

/// Exclude a large virtual reservation from core dumps. Without this, the
/// kernel walks the multi-TB sandbox reservation when writing a coredump,
/// which can take minutes even though almost none of it is resident. See
/// core(5) on MADV_DONTDUMP. No-op on non-Linux platforms; other OSes either
/// already skip PROT_NONE mappings or don't expose an equivalent knob.
pub unsafe fn exclude_reservation_from_core_dump(base: usize, size: usize) {
    // Best-effort: ignore failures (e.g. old kernels without MADV_DONTDUMP).
    madvise(base as *mut rt::c_void, size, 16);
}

/// Default in-sandbox allocator that is shared by all ArraybufferAllocator
/// default implementations and the per-IsolateGroup in-sandbox allocator.
///
/// This allocator is not optimized for performance! See
/// `v8::V8::set_in_sandbox_allocator()` to set a different allocator.
///
/// The allocator only lazily initializes itself on first operation as it is
/// assumed that it is replaced with a different allocator for production use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultInSandboxAllocator {
    pub base: Allocator,
    pub region_alloc: UniquePtrRegionAllocator,
    pub end_of_accessible_region: usize,
    pub sandbox: *mut Sandbox,
    pub mutex: Mutex,
}

impl DefaultInSandboxAllocator {
    /// Use a region allocator with a "page size" of 128 bytes as a reasonable
    /// compromise between the number of regions it has to manage and the amount
    /// of memory wasted due to rounding allocation sizes up to the page size.
    pub const ALLOCATION_GRANULARITY: usize = 128;

    /// The backing memory's accessible region is grown in chunks of this size.
    pub const CHUNK_SIZE: usize = (1 * MB) as usize;

    #[inline]
    pub unsafe fn is_initialized(this: *const Self) -> bool { (*this).region_alloc.to_bool() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultInSandboxAllocatorVtable {
    pub destroy: unsafe fn(*mut DefaultInSandboxAllocator),
    pub delete: unsafe fn(*mut DefaultInSandboxAllocator),
    pub allocate: unsafe fn(*mut DefaultInSandboxAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut DefaultInSandboxAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized_or_crash: unsafe fn(*mut DefaultInSandboxAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut DefaultInSandboxAllocator, *mut rt::c_void),
}

pub static DEFAULT_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<DefaultInSandboxAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultInSandboxAllocatorVtable {
            destroy: DefaultInSandboxAllocator::destroy,
            delete: |p0| unsafe {
                DefaultInSandboxAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: DefaultInSandboxAllocator::allocate,
            allocate_uninitialized: DefaultInSandboxAllocator::allocate_uninitialized,
            allocate_uninitialized_or_crash: DefaultInSandboxAllocator::allocate_uninitialized_or_crash,
            free: DefaultInSandboxAllocator::free,
        },
    },));

impl DefaultInSandboxAllocator {
    pub unsafe fn construct(this: *mut Self, sandbox: *mut Sandbox) {
        *(this as *mut Allocator) = Allocator::new();
        (*this).base.vptr = &raw const DEFAULT_IN_SANDBOX_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).region_alloc = UniquePtrRegionAllocator::new();
        (*this).end_of_accessible_region = 0;
        (*this).sandbox = sandbox;
        Mutex::construct(&raw mut (*this).mutex);
    }
}

impl Construct for DefaultInSandboxAllocator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, sandbox: *mut Sandbox) { DefaultInSandboxAllocator::construct(this, sandbox) }
}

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
        UniquePtrRegionAllocator::assign_move_unique_ptr_move(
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
        UniquePtrRegionAllocator::reset::<()>(&raw mut (*this).region_alloc, std::ptr::null_mut::<RegionAllocator>());
        Mutex::destroy(&raw mut (*this).mutex);
        UniquePtrRegionAllocator::destroy_2::<()>(&raw mut (*this).region_alloc);
        Allocator::destroy(this as *mut Allocator);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for DefaultInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DefaultInSandboxAllocator::destroy(this) }
}

impl DefaultInSandboxAllocator {
    pub unsafe fn allocate(this: *mut Self, mut length: usize) -> *mut rt::c_void {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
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

    pub unsafe fn allocate_uninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        Self::allocate(this, length)
    }

    pub unsafe fn allocate_uninitialized_or_crash(this: *mut Self, mut length: usize) -> *mut rt::c_void {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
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
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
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

pub static DEFAULT_SANDBOX: rt::Global<*mut Sandbox> = rt::Global::new(std::ptr::null_mut::<Sandbox>());

/// Best-effort function to determine the approximate size of the virtual
/// address space that can be addressed by this process. Used to determine
/// appropriate sandbox size and placement.
/// The value returned by this function will always be a power of two.
pub unsafe fn determine_address_space_limit() -> usize {
    // Assume 48 bits by default, which seems to be the most common configuration.
    let default_virtual_address_bits: u32 = 48;
    // 36 bits should realistically be the lowest value we could ever see.
    let min_virtual_address_bits: u32 = 36;
    let max_virtual_address_bits: u32 = 64;
    let mut hardware_virtual_address_bits = default_virtual_address_bits;
    rt::local!(cpu = CPU::construct());
    if CPU::exposes_num_virtual_address_bits(cpu) {
        hardware_virtual_address_bits = CPU::num_virtual_address_bits(cpu) as u32;
    }
    // Assume virtual address space is split 50/50 between userspace and kernel.
    hardware_virtual_address_bits = hardware_virtual_address_bits.wrapping_sub(1);
    // Check if there is a software-imposed limits on the size of the address
    // space. For example, older Windows versions limit the address space to 8TB:
    // https://learn.microsoft.com/en-us/windows/win32/memory/memory-limits-for-windows-releases).
    let software_limit = SysInfo::address_space_end();
    // Compute the next power of two that is larger or equal to the limit.
    let software_virtual_address_bits: u32 =
        64u32.wrapping_sub(count_leading_zeros_usize(software_limit.wrapping_sub(1)));
    // The available address space is the smaller of the two limits.
    let mut virtual_address_bits = hardware_virtual_address_bits.min(software_virtual_address_bits);
    // Guard against nonsensical values.
    if virtual_address_bits < min_virtual_address_bits || virtual_address_bits > max_virtual_address_bits {
        virtual_address_bits = default_virtual_address_bits;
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
        if (*V8_FLAGS.p()).sandbox_prohibit_insecure_mode.to_bool() {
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
        UniquePtrVirtualAddressSpace::assign_move::<(), ()>(
            &raw mut (*this).address_space,
            &mut rt::scoped(((**(vas as *const *const VirtualAddressSpaceVtable)).allocate_subspace)(
                vas,
                hint,
                true_reservation_size,
                SANDBOX_ALIGNMENT,
                sandbox_max_permissions as i32,
                rt::same_bytes(sandbox_pkey),
                rt::same_bytes(optional::<SharedMemoryHandle>::from_nullopt_t(NULLOPT)),
            ))
            .0,
        );
        if !(*this).address_space.to_bool() {
            return false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            let object = (*this).address_space.arrow();
            ((**(object as *const *const VirtualAddressSpaceVtable)).set_name)(object, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    *SANDBOX_ADDRESS_SPACE_NAME.p(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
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
        <shared_ptr<Allocator>>::assign_shared_ptr_move::<DefaultInSandboxAllocator>(
            &raw mut (*this).in_sandbox_allocator,
            &mut rt::scoped(make_shared::<*mut Self, DefaultInSandboxAllocator, *mut Self>(this)).0,
        );
        if use_guard_regions {
            let front = (*this).reservation_base;
            let back = (*this).end;
            // These must succeed since nothing was allocated in the subspace yet.
            let object = (*this).address_space.arrow();
            rt::check!(
                ((**(object as *const *const VirtualAddressSpaceVtable)).allocate_guard_region)(
                    object,
                    front,
                    SANDBOX_GUARD_REGION_SIZE
                ),
                v8_fatal,
                c"address_space_->AllocateGuardRegion(front, kSandboxGuardRegionSize)"
            );
            let object_2 = (*this).address_space.arrow();
            rt::check!(((**(object_2 as *const *const VirtualAddressSpaceVtable)).allocate_guard_region)(object_2, back, SANDBOX_GUARD_REGION_SIZE + ADDITIONAL_TRAILING_GUARD_REGION_SIZE), v8_fatal, c"address_space_->AllocateGuardRegion( back, kSandboxGuardRegionSize + kAdditionalTrailingGuardRegionSize)");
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
        if (*V8_FLAGS.p()).random_seed.to_i32() != 0 {
            RandomNumberGenerator::set_seed(rng, (*V8_FLAGS.p()).random_seed.to_i32() as isize);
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
        UniquePtrVirtualAddressSpace::assign::<
            EmulatedVirtualAddressSubspace,
            default_delete<EmulatedVirtualAddressSubspace>,
        >(
            &raw mut (*this).address_space,
            &mut rt::scoped(make_unique_emulated_virtual_address_subspace(
                vas,
                (*this).reservation_base,
                (*this).reservation_size,
                (*this).size,
            ))
            .0,
        );
        <shared_ptr<PageAllocator>>::assign_unique_ptr_virtual_address_space_page_allocator(
            &raw mut (*this).sandbox_page_allocator,
            &mut rt::scoped(make_unique_virtual_address_space_page_allocator((*this).address_space.get())).0,
        );
        <shared_ptr<Allocator>>::assign_shared_ptr_move::<DefaultInSandboxAllocator>(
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

    /// Initialize the constant objects for this sandbox.
    pub unsafe fn initialize_constants(this: *mut Self) {
        // Place the empty backing store buffer at the end of the sandbox, so that any
        // accidental access to it will most likely hit a guard page.
        SandboxedPointerConstants::set_empty_backing_store_buffer(
            &raw mut (*this).constants,
            (*this).end.wrapping_sub(1),
        );
    }

    /// *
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
            UniquePtrVirtualAddressSpace::reset_virtual_address_space(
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

    pub unsafe fn initialize_default_once_per_process(platform: *mut Platform, vas: *mut VirtualAddressSpace) {
        if DEFAULT_SANDBOX_GUARD.begin() {
            LeakyObject::<Self>::construct_2(INITIALIZE_DEFAULT_ONCE_PER_PROCESS_DEFAULT_SANDBOX.p());
            DEFAULT_SANDBOX_GUARD.end();
        }
        *DEFAULT_SANDBOX.p() = LeakyObject::<Self>::get(INITIALIZE_DEFAULT_ONCE_PER_PROCESS_DEFAULT_SANDBOX.p());
        Self::initialize(*DEFAULT_SANDBOX.p(), platform, vas);
    }
}

pub static INITIALIZE_DEFAULT_ONCE_PER_PROCESS_DEFAULT_SANDBOX: rt::Global<LeakyObject<Sandbox>> = rt::Global::zeroed();

pub static DEFAULT_SANDBOX_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Sandbox {
    pub unsafe fn tear_down_default() { Self::tear_down(Self::get_default()); }

    /// Create a new sandbox allocating a fresh pointer cage.
    /// If new sandboxes cannot be created in this build configuration, abort.
    ///
    pub unsafe fn make(platform: *mut Platform, vas: *mut VirtualAddressSpace) -> *mut Self {
        if !false {
            fatal!(c"Creation of new sandboxes requires enabling multiple pointer compression cages at build-time");
        }
        let sandbox = rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new());
        Self::initialize(sandbox, platform, vas);
        check!(
            !(*V8_FLAGS.p()).sandbox_testing.to_bool() && !FlagValues::SANDBOX_FUZZING.to_bool(),
            c"!v8_flags.sandbox_testing && !v8_flags.sandbox_fuzzing"
        );
        sandbox
    }

    /// Sets a custom in-sandbox allocator that can be retrieved with
    /// `in_sandbox_allocator()`.
    pub unsafe fn set_in_sandbox_allocator(this: *mut Self, mut allocator: shared_ptr<Allocator>) {
        let _allocator = rt::guard(&raw mut allocator);
        <shared_ptr<Allocator>>::assign_move(&raw mut (*this).in_sandbox_allocator, &raw mut allocator);
    }
}
