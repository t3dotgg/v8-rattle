// Copyright 2021 Google Inc. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/google_benchmark_chrome/src/src/perf_counters.cc, third_party/google_benchmark_chrome/src/src/perf_counters.h

use crate::imports::{
    __errno_location, close, closedir, ioctl, open64, opendir, pfm_get_os_event_encoding, pfm_initialize, readdir,
    strerror,
};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::linux::perf_event::{PERF_COUNT_HW_MAX, PERF_FORMAT_GROUP, PERF_TYPE_HARDWARE, perf_event_attr};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseUsizeVector_2, optional_2};
use crate::lib::string::{CharTraitsI8, add_move_str, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::PairStringBasicStringConstF64;
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorI32Allocator, VectorStringAllocator, VectorStringPairAllocatorF64,
};
use crate::lib::x86_64_linux_gnu::bits::dirent::dirent;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::clobber_memory;
use crate::third_party::google_benchmark_chrome::src::src::log::{
    get_error_log_instance, get_null_log_instance, shl, shl_i8_array, shl_i8_ptr, shl_string,
};
use crate::third_party::libpfm4::src::include::perfmon::perf_event::perf_event_open;
use crate::third_party::libpfm4::src::include::perfmon::pfmlib::pfm_os_t;
use crate::third_party::libpfm4::src::include::perfmon::pfmlib_perf_event::pfm_perf_encode_arg_t;

// C4251: <symbol> needs to have dll-interface to be used by clients of class

/// Typically, we can only read a small number of counters. There is also a
/// padding preceding counter values, when reading multiple counters with one
/// syscall (which is desirable). PerfCounterValues abstracts these details.
/// The implementation ensures the storage is inlined, and allows 0-based
/// indexing into the counter values.
/// The object is used in conjunction with a PerfCounters object, by passing it
/// to Snapshot(). The Read() method relocates individual reads, discarding
/// the initial padding from each group leader in the values buffer such that
/// all user accesses through the [] operator are correct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfCounterValues {
    pub values: array<usize, 34>,
    pub nr_counters: usize,
}

impl PerfCounterValues {
    #[inline]
    pub unsafe fn construct(this: *mut Self, nr_counters: usize) {
        (*this).nr_counters = nr_counters;
        get_null_log_instance();
    }

    /// We are reading correctly now so the values don't need to skip padding
    #[inline]
    pub unsafe fn index(this: *const Self, pos: usize) -> usize {
        *array::<usize, 34>::index_const(&raw const (*this).values, pos)
    }

    /// Increased the maximum to 32 only since the buffer
    /// is std::array<> backed
    pub const MAX_COUNTERS: usize = 32;
}

pub static MAX_COUNTERS_STATIC: rt::Const<usize> = rt::Const::new(PerfCounterValues::MAX_COUNTERS);

/// Collect PMU counters. The object, once constructed, is ready to be used by
/// calling read(). PMU counter collection is enabled from the time create() is
/// called, to obtain the object, until the object's destructor is called.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfCounters {
    pub counter_ids: VectorI32Allocator,
    pub leader_ids: VectorI32Allocator,
    pub counter_names: VectorStringAllocator,
}

impl PerfCounters {
    /// Returns an empty object
    #[inline]
    pub unsafe fn no_counters(ret: *mut Self) { *ret = Self::new(); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::close_counters(this);
        VectorStringAllocator::destroy_2(&raw mut (*this).counter_names);
        VectorI32Allocator::destroy(&raw mut (*this).leader_ids);
        VectorI32Allocator::destroy(&raw mut (*this).counter_ids);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            counter_ids: VectorI32Allocator::new(),
            leader_ids: VectorI32Allocator::new(),
            counter_names: VectorStringAllocator::new(),
        }
    }

    /// Take a snapshot of the current value of the counters into the provided
    /// valid PerfCounterValues storage. The values are populated such that:
    /// names()[i]'s value is (*values)[i]
    #[inline(always)]
    pub unsafe fn snapshot(this: *const Self, values: *mut PerfCounterValues) -> bool {
        PerfCounterValues::read(values, &raw const (*this).leader_ids)
            == VectorI32Allocator::size(&raw const (*this).counter_ids)
    }

    #[inline]
    pub unsafe fn names(this: *const Self) -> *const VectorStringAllocator { &raw const (*this).counter_names }

    #[inline]
    pub unsafe fn num_counters(this: *const Self) -> usize {
        VectorStringAllocator::size(&raw const (*this).counter_names)
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        counter_names: *const VectorStringAllocator,
        counter_ids: *mut VectorI32Allocator,
        leader_ids: *mut VectorI32Allocator,
    ) {
        (*this).counter_ids = VectorI32Allocator::new_move(counter_ids);
        (*this).leader_ids = VectorI32Allocator::new_move(leader_ids);
        VectorStringAllocator::construct_copy_string(&raw mut (*this).counter_names, counter_names);
    }
}

impl rt::Destroy for PerfCounters {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerfCounters) { PerfCounters::destroy(this) }
}

/// Typical usage of the above primitives.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfCountersMeasurement {
    pub counters: PerfCounters,
    pub valid_read: bool,
    pub start_values: PerfCounterValues,
    pub end_values: PerfCounterValues,
}

impl PerfCountersMeasurement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PerfCounters::destroy(&raw mut (*this).counters); }

    #[inline]
    pub unsafe fn num_counters(this: *const Self) -> usize { PerfCounters::num_counters(&raw const (*this).counters) }

    #[inline]
    pub unsafe fn names(this: *const Self) -> *const VectorStringAllocator {
        PerfCounters::names(&raw const (*this).counters)
    }

    #[inline(always)]
    pub unsafe fn start(this: *mut Self) -> bool {
        if Self::num_counters(this) == 0 {
            return true;
        }
        // Tell the compiler to not move instructions above/below where we take
        // the snapshot.
        clobber_memory();
        (*this).valid_read &= PerfCounters::snapshot(&raw const (*this).counters, &raw mut (*this).start_values);
        clobber_memory();
        (*this).valid_read
    }

    #[inline(always)]
    pub unsafe fn stop(this: *mut Self, measurements: *mut VectorStringPairAllocatorF64) -> bool {
        if Self::num_counters(this) == 0 {
            return true;
        }
        // Tell the compiler to not move instructions above/below where we take
        // the snapshot.
        clobber_memory();
        (*this).valid_read &= PerfCounters::snapshot(&raw const (*this).counters, &raw mut (*this).end_values);
        clobber_memory();
        let mut i: usize = 0;
        while i < VectorStringAllocator::size(PerfCounters::names(&raw const (*this).counters)) {
            let mut measurement = PerfCounterValues::index(&raw const (*this).end_values, i) as f64
                - PerfCounterValues::index(&raw const (*this).start_values, i) as f64;
            {
                rt::temp!(t, PairStringBasicStringConstF64);
                PairStringBasicStringConstF64::construct_with_u1_3::<*const basic_string<i8>>(
                    t.p(),
                    VectorStringAllocator::index_const(PerfCounters::names(&raw const (*this).counters), i),
                    &raw mut measurement,
                );
                VectorStringPairAllocatorF64::push_back_move_move_7(measurements, t.live());
            }
            i += 1;
        }
        (*this).valid_read
    }
}

impl rt::Destroy for PerfCountersMeasurement {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerfCountersMeasurement) { PerfCountersMeasurement::destroy(this) }
}

impl PerfCounterValues {
    /// This reading is complex and as the goal of this class is to
    /// abstract away the intrincacies of the reading process, this is
    /// a better place for it
    pub unsafe fn read(this: *mut Self, leaders: *const VectorI32Allocator) -> usize {
        // Create a pointer for multiple reads
        let bufsize = array::<usize, 34>::size_2(&raw const (*this).values).wrapping_mul(size_of::<usize>());
        let mut ptr = array::<usize, 34>::data(&raw mut (*this).values) as *mut i8;
        let mut size = bufsize;
        for lead in rt::values(VectorI32Allocator::begin_const(leaders).__i, VectorI32Allocator::end_const(leaders).__i)
        {
            let read_bytes = read(lead, ptr as *mut rt::c_void, size);
            if read_bytes >= size_of::<usize>() as isize {
                // Actual data bytes are all bytes minus initial padding
                let data_bytes = read_bytes as usize - size_of::<usize>();
                // This should be very cheap since it's in hot cache
                rt::memmove(ptr as *mut rt::c_void, ptr.add(size_of::<usize>()) as *const rt::c_void, data_bytes);
                // Increment our counters
                ptr = ptr.add(data_bytes);
                size = size.wrapping_sub(data_bytes);
            } else {
                let err = *__errno_location();
                shl_i8_array::<2>(
                    shl_i8_ptr(
                        shl_i8_array::<2>(
                            shl::<i32>(
                                shl_i8_array::<8>(
                                    shl::<i32>(
                                        shl_i8_array::<20>(
                                            get_error_log_instance(),
                                            rt::literal(b"Error reading lead \0"),
                                        ),
                                        &raw const lead,
                                    ),
                                    rt::literal(b" errno:\0"),
                                ),
                                &raw const err,
                            ),
                            rt::literal(b" \0"),
                        ),
                        &strerror(err),
                    ),
                    rt::literal(b"\n\0"),
                );
                return 0;
            }
        }
        bufsize.wrapping_sub(size) / size_of::<usize>()
    }
}

pub static PERF_COUNTERS_SUPPORTED: rt::Const<bool> = rt::Const::new(true);

impl PerfCounters {
    /// Platform-specific implementations may choose to do some library
    /// initialization here.
    /// Initializes libpfm only on the first call.  Returns whether that single
    /// initialization was successful.
    pub unsafe fn initialize() -> bool {
        // Function-scope static gets initialized only once on first call.
        if INITIALIZE_SUCCESS_GUARD.begin() {
            *INITIALIZE_SUCCESS.start() =
                PerfCountersInitializeClosure::call(&PerfCountersInitializeClosure { _empty: 0 });
            INITIALIZE_SUCCESS_GUARD.end();
        }
        *INITIALIZE_SUCCESS.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfCountersInitializeClosure {
    pub _empty: u8,
}

impl PerfCountersInitializeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool { pfm_initialize() == 0 }
}

/// Function-scope static gets initialized only once on first call.
pub static INITIALIZE_SUCCESS: rt::Late<bool> = rt::Late::zeroed();

pub static INITIALIZE_SUCCESS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PerfCounters {
    /// Check if the given counter is supported, if the app wants to
    /// check before passing
    pub unsafe fn is_counter_supported(name: *const basic_string<i8>) -> bool {
        Self::initialize();
        let mut attr = rt::room!(perf_event_attr);
        rt::memset_inline(&raw mut attr as *mut rt::c_void, 0i32, size_of::<perf_event_attr>());
        let mut arg = rt::room!(pfm_perf_encode_arg_t);
        rt::memset_inline(&raw mut arg as *mut rt::c_void, 0i32, size_of::<pfm_perf_encode_arg_t>());
        arg.attr = &raw mut attr;
        let mode: i32 = 8; // user mode only
        let ret_ = pfm_get_os_event_encoding(
            <basic_string<i8>>::c_str(name),
            mode,
            pfm_os_t::PFM_OS_PERF_EVENT_EXT,
            &raw mut arg as *mut rt::c_void,
        );
        ret_ == 0
    }
}

pub unsafe fn query_cpupmu_types(
    ret: *mut optional_2<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>,
) {
    rt::scoped!(VectorElementOfImplCorpusTypeAllocator, types = VectorElementOfImplCorpusTypeAllocator::new());
    let dir = opendir(c"/sys/bus/event_source/devices".as_ptr());
    if dir.is_null() {
        *ret = optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::from_nullopt_t(
            NULLOPT,
        );
        return;
    }
    loop {
        let mut ent = readdir(dir);
        if ent.is_null() {
            break;
        }
        let name_str = basic_string_view::<i8, CharTraitsI8>::from_s(&raw mut (*ent).d_name as *const i8);
        let node_path = QueryCPUPMUTypesClosure { ent: &raw mut ent };
        rt::local!(st, stat);
        if {
            rt::temp!(t, basic_string<i8>);
            eq(
                name_str,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"cpu".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                name_str,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"cpum_cf".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ) || crate::lib::x86_64_linux_gnu::sys::stat::stat(
                <basic_string<i8>>::c_str({
                    QueryCPUPMUTypesClosure::call(t.p(), &raw const node_path, c"cpus".as_ptr());
                    t.live()
                }),
                st,
            ) == 0
                || *__errno_location() != 2
        } {
            let type_fd: i32 = {
                rt::temp!(t, basic_string<i8>);
                QueryCPUPMUTypesClosure::call(t.p(), &raw const node_path, c"type".as_ptr());
                open64(<basic_string<i8>>::c_str(t.live()), 0)
            };
            if type_fd < 0 {
                closedir(dir);
                *ret =
                    optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::from_nullopt_t(
                        NULLOPT,
                    );
                return;
            }
            let mut type_str: [i8; 32] = [0; 32];
            let res = read(type_fd, &raw mut type_str as *mut rt::c_void, size_of::<[i8; 32]>() - 1);
            close(type_fd);
            if res < 0 {
                closedir(dir);
                *ret =
                    optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::from_nullopt_t(
                        NULLOPT,
                    );
                return;
            }
            let mut type_: usize = 0;
            if rt::sscanf(&raw mut type_str as *const i8, c"%lu".as_ptr(), rt::va!(&raw mut type_)) != 1 {
                closedir(dir);
                *ret =
                    optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::from_nullopt_t(
                        NULLOPT,
                    );
                return;
            }
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut types, type_);
        }
    }
    closedir(dir);
    *ret = optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::from_v(&raw mut types);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryCPUPMUTypesClosure {
    pub ent: *mut *mut dirent,
}

impl QueryCPUPMUTypesClosure {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, node: *const i8) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_str(
                t_3.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"/sys/bus/event_source/devices/".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        &raw mut (**(*this).ent).d_name as *const i8,
                    );
                    t_2.live()
                },
                c"/".as_ptr(),
            );
            add_move_str(ret, t_3.live(), node);
        }
    }
}

pub unsafe fn get_pmu_types_for_event(ret: *mut VectorElementOfImplCorpusTypeAllocator, attr: *const perf_event_attr) {
    // Replicate generic hardware events on all CPU PMUs.
    if (*attr).type_ == PERF_TYPE_HARDWARE && (*attr).config < PERF_COUNT_HW_MAX as u64 {
        {
            rt::object!(optional_2<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>, types = query_cpupmu_types());
            if optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::to_bool(types) {
                VectorElementOfImplCorpusTypeAllocator::construct_copy(
                    ret,
                    optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::deref_mut(
                        types,
                    ),
                );
                return;
            }
        }
    }
    VectorElementOfImplCorpusTypeAllocator::construct_from_initializer_list(
        ret,
        initializer_list::<usize> { __begin: &[0usize] as *const [usize; 1] as *const usize, __size: 1 },
    );
}

impl PerfCounters {
    /// Return a PerfCounters object ready to read the counters with the names
    /// specified. The values are user-mode only. The counter name format is
    /// implementation and OS specific.
    /// In case of failure, this method will in the worst case return an
    /// empty object whose state will still be valid.
    pub unsafe fn create(ret: *mut Self, counter_names: *const VectorStringAllocator) {
        if !VectorStringAllocator::empty(counter_names) {
            Self::initialize();
        }
        // Valid counters will populate these arrays but we start empty
        rt::scoped!(VectorStringAllocator, valid_names = VectorStringAllocator::new());
        rt::scoped!(VectorI32Allocator, counter_ids = VectorI32Allocator::new());
        rt::scoped!(VectorI32Allocator, leader_ids = VectorI32Allocator::new());
        // Resize to the maximum possible
        VectorStringAllocator::reserve(&raw mut valid_names, VectorStringAllocator::size(counter_names));
        VectorI32Allocator::reserve(&raw mut counter_ids, VectorStringAllocator::size(counter_names));
        let counter_mode: i32 = 8; // user mode only
        // Group leads will be assigned on demand. The idea is that once we cannot
        // create a counter descriptor, the reason is that this group has maxed out
        // so we set the group_id again to -1 and retry - giving the algorithm a
        // chance to create a new group leader to hold the next set of counters.
        let mut group_id: i32 = -1;
        // Loop through all performance counters
        let mut i: usize = 0;
        'outer: while i < VectorStringAllocator::size(counter_names) {
            'next: {
                // we are about to push into the valid names vector
                // check if we did not reach the maximum
                if VectorStringAllocator::size(&raw const valid_names) == PerfCounterValues::MAX_COUNTERS {
                    // Log a message if we maxed out and stop adding
                    shl_i8_array::<61>(
                        shl::<usize>(
                            shl_i8_array::<6>(
                                shl::<usize>(
                                    shl_i8_array::<42>(
                                        shl::<usize>(
                                            get_error_log_instance(),
                                            &VectorStringAllocator::size(counter_names),
                                        ),
                                        rt::literal(b" counters were requested. The maximum is \0"),
                                    ),
                                    MAX_COUNTERS_STATIC.p(),
                                ),
                                rt::literal(b" and \0"),
                            ),
                            &VectorStringAllocator::size(&raw const valid_names),
                        ),
                        rt::literal(b" were already added. All remaining counters will be ignored\n\0"),
                    );
                    // stop the loop and return what we have already
                    break 'outer;
                }
                // Check if this name is empty
                let name = VectorStringAllocator::index_const(counter_names, i);
                if <basic_string<i8>>::empty(name) {
                    shl_i8_array::<49>(
                        get_error_log_instance(),
                        rt::literal(b"A performance counter name was the empty string\n\0"),
                    );
                    break 'next;
                }
                // Here first means first in group, ie the group leader
                let is_first = group_id < 0;
                // This struct will be populated by libpfm from the counter string
                // and then fed into the syscall perf_event_open
                let mut attr = perf_event_attr {
                    type_: 0,
                    size: 0,
                    config: 0,
                    sample_period: 0,
                    sample_type: 0,
                    read_format: 0,
                    bits_40: 0,
                    bits_44: 0,
                    wakeup_events: 0,
                    bp_type: 0,
                    bp_addr: 0,
                    bp_len: 0,
                    branch_sample_type: 0,
                    sample_regs_user: 0,
                    sample_stack_user: 0,
                    clockid: 0,
                    sample_regs_intr: 0,
                    aux_watermark: 0,
                    sample_max_stack: 0,
                    __reserved_2: 0,
                    aux_sample_size: 0,
                    __reserved_3: 0,
                    sig_data: 0,
                };
                attr.size = size_of::<perf_event_attr>() as u32;
                // This is the input struct to libpfm.
                let mut arg = pfm_perf_encode_arg_t {
                    attr: std::ptr::null_mut::<perf_event_attr>(),
                    fstr: std::ptr::null_mut::<*mut i8>(),
                    size: 0,
                    idx: 0,
                    cpu: 0,
                    flags: 0,
                    pad0: 0,
                };
                arg.attr = &raw mut attr;
                let pfm_get = pfm_get_os_event_encoding(
                    <basic_string<i8>>::c_str(name),
                    counter_mode,
                    pfm_os_t::PFM_OS_PERF_EVENT,
                    &raw mut arg as *mut rt::c_void,
                );
                if pfm_get != 0 {
                    shl_i8_array::<2>(
                        shl_string(
                            shl_i8_array::<35>(
                                get_error_log_instance(),
                                rt::literal(b"Unknown performance counter name: \0"),
                            ),
                            name,
                        ),
                        rt::literal(b"\n\0"),
                    );
                    break 'next;
                }
                // We then proceed to populate the remaining fields in our attribute struct
                // Note: the man page for perf_event_create suggests inherit = true and
                // read_format = PERF_FORMAT_GROUP don't work together, but that's not the
                // case.
                attr.set_disabled(is_first as u64);
                attr.set_inherit(true as u64);
                attr.set_pinned(is_first as u64);
                attr.set_exclude_kernel(true as u64);
                attr.set_exclude_user(false as u64);
                attr.set_exclude_hv(true as u64);
                // Read all counters in a group in one read.
                // | PERF_FORMAT_TOTAL_TIME_ENABLED |
                // PERF_FORMAT_TOTAL_TIME_RUNNING;
                attr.read_format = PERF_FORMAT_GROUP as u64;
                let base_config = attr.config as usize;
                {
                    rt::object!(
                        VectorElementOfImplCorpusTypeAllocator,
                        range = get_pmu_types_for_event(&raw const attr)
                    );
                    for pmu in rt::values(
                        VectorElementOfImplCorpusTypeAllocator::begin(range).__i,
                        VectorElementOfImplCorpusTypeAllocator::end(range).__i,
                    ) {
                        attr.config = ((pmu << 32) | base_config) as u64;
                        let mut id: i32 = -1;
                        while id < 0 {
                            // Retry syscall as it was interrupted often (b/64774091).
                            for _ in 0..NR_OF_SYSCALL_RETRIES {
                                id = perf_event_open(&raw mut attr, 0, -1, group_id, 0);
                                if id >= 0 || *__errno_location() != 4 {
                                    break;
                                }
                            }
                            if id < 0 {
                                // If the file descriptor is negative we might have reached a limit
                                // in the current group. Set the group_id to -1 and retry
                                if group_id >= 0 {
                                    // Create a new group
                                    group_id = -1;
                                } else {
                                    // At this point we have already retried to set a new group id and
                                    // failed. We then give up.
                                    break;
                                }
                            }
                        }
                        // We failed to get a new file descriptor. We might have reached a hard
                        // hardware limit that cannot be resolved even with group multiplexing
                        if id < 0 {
                            shl_i8_array::<12>(
                                shl_string(
                                    shl_i8_array::<70>(
                                        get_error_log_instance(),
                                        rt::literal(
                                            b"***WARNING** Failed to get a file descriptor for performance counter \0",
                                        ),
                                    ),
                                    name,
                                ),
                                rt::literal(b". Ignoring\n\0"),
                            );
                            // We give up on this counter but try to keep going
                            // as the others would be fine
                            continue;
                        }
                        if group_id < 0 {
                            // This is a leader, store and assign it to the current file descriptor
                            VectorI32Allocator::push_back(&raw mut leader_ids, id);
                            group_id = id;
                        }
                        // This is a valid counter, add it to our descriptor's list
                        VectorI32Allocator::push_back(&raw mut counter_ids, id);
                        VectorStringAllocator::push_back_string_basic_string_2(&raw mut valid_names, name);
                    }
                }
            }
            i += 1;
        }
        // Loop through all group leaders activating them
        // There is another option of starting ALL counters in a process but
        // that would be far reaching an intrusion. If the user is using PMCs
        // by themselves then this would have a side effect on them. It is
        // friendlier to loop through all groups individually.
        for lead in rt::values(
            VectorI32Allocator::begin(&raw mut leader_ids).__i,
            VectorI32Allocator::end(&raw mut leader_ids).__i,
        ) {
            if ioctl(
                lead,
                ((0 << (0i32 + 8 + 8 + 14))
                    | ((b'$' as i32) << (0i32 + 8)) as u32
                    | (0 << 0)
                    | (0i32 << (0i32 + 8 + 8)) as u32) as usize,
            ) != 0
            {
                // This should never happen but if it does, we give up on the
                // entire batch as recovery would be a mess.
                shl_i8_array::<68>(
                    get_error_log_instance(),
                    rt::literal(b"***WARNING*** Failed to start counters. Clearing out all counters.\n\0"),
                );
                // Close all performance counters
                for id in rt::values(
                    VectorI32Allocator::begin(&raw mut counter_ids).__i,
                    VectorI32Allocator::end(&raw mut counter_ids).__i,
                ) {
                    close(id);
                }
                // Return an empty object so our internal state is still good and
                // the process can continue normally without impact
                Self::no_counters(ret);
                return;
            }
        }
        Self::construct(ret, &raw const valid_names, &raw mut counter_ids, &raw mut leader_ids);
    }
}

pub const NR_OF_SYSCALL_RETRIES: usize = 5;

impl PerfCounters {
    pub unsafe fn close_counters(this: *const Self) {
        if VectorI32Allocator::empty(&raw const (*this).counter_ids) {
            return;
        }
        for lead in rt::values(
            VectorI32Allocator::begin_const(&raw const (*this).leader_ids).__i,
            VectorI32Allocator::end_const(&raw const (*this).leader_ids).__i,
        ) {
            ioctl(
                lead,
                ((0 << (0i32 + 8 + 8 + 14))
                    | ((b'$' as i32) << (0i32 + 8)) as u32
                    | (1 << 0)
                    | (0i32 << (0i32 + 8 + 8)) as u32) as usize,
            );
        }
        for fd in rt::values(
            VectorI32Allocator::begin_const(&raw const (*this).counter_ids).__i,
            VectorI32Allocator::end_const(&raw const (*this).counter_ids).__i,
        ) {
            close(fd);
        }
    }
}

impl PerfCountersMeasurement {
    pub unsafe fn construct(this: *mut Self, counter_names: *const VectorStringAllocator) {
        (*this).counters = PerfCounters::new();
        (*this).valid_read = true;
        PerfCounterValues::construct(&raw mut (*this).start_values, VectorStringAllocator::size(counter_names));
        PerfCounterValues::construct(&raw mut (*this).end_values, VectorStringAllocator::size(counter_names));
        {
            rt::temp!(t, PerfCounters);
            PerfCounters::create(t.p(), counter_names);
            PerfCounters::assign_move(&raw mut (*this).counters, t.live());
        }
    }
}

impl PerfCounters {
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::close_counters(this);
            VectorI32Allocator::assign_move(&raw mut (*this).counter_ids, &raw mut (*other).counter_ids);
            VectorI32Allocator::assign_move(&raw mut (*this).leader_ids, &raw mut (*other).leader_ids);
            VectorStringAllocator::assign_move_move(&raw mut (*this).counter_names, &raw mut (*other).counter_names);
        }
        this
    }
}
