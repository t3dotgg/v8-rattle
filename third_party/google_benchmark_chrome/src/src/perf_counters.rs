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

use crate::imports::{__errno_location, close, closedir, ioctl, open64, opendir, readdir, strerror};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::linux::perf_event::{PERF_COUNT_HW_MAX, PERF_FORMAT_GROUP, PERF_TYPE_HARDWARE, perf_event_attr};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalUsizeVector};
use crate::lib::string::{add_string, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairF64, vector};
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::clobber_memory;
use crate::third_party::google_benchmark_chrome::src::src::log::{
    get_error_log_instance, get_null_log_instance, shl, shl_2, shl_i8, shl_string,
};
use crate::third_party::libpfm4::src::include::perfmon::perf_event::perf_event_open;
use crate::third_party::libpfm4::src::include::perfmon::pfmlib::{pfm_get_os_event_encoding, pfm_initialize, pfm_os_t};
use crate::third_party::libpfm4::src::include::perfmon::pfmlib_perf_event::pfm_perf_encode_arg_t;
use rt::{Place as _, Ptr, Text as _};

// C4251: <symbol> needs to have dll-interface to be used by clients of class

/// Typically, we can only read a small number of counters. There is also a
/// padding preceding counter values, when reading multiple counters with one
/// syscall (which is desirable). PerfCounterValues abstracts these details.
/// The implementation ensures the storage is inlined, and allows 0-based
/// indexing into the counter values.
/// The object is used in conjunction with a PerfCounters object, by passing it
/// to Snapshot(). The read() method relocates individual reads, discarding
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
    pub unsafe fn construct(&self, nr_counters: usize) {
        self.m().nr_counters = nr_counters;
        get_null_log_instance();
    }

    /// We are reading correctly now so the values don't need to skip padding
    #[inline]
    pub unsafe fn index(&self, pos: usize) -> usize { *self.values.index(pos) }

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
    pub counter_ids: vector<i32, allocator<i32>>,
    pub leader_ids: vector<i32, allocator<i32>>,
    pub counter_names: vector<string, allocator<string>>,
}

impl PerfCounters {
    /// Returns an empty object
    #[inline]
    pub unsafe fn no_counters(ret: Ptr<Self>) { *ret.m() = Self::new(); }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.close_counters();
        self.counter_names.destroy_2();
        self.leader_ids.destroy();
        self.counter_ids.destroy();
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { counter_ids: vector::new(), leader_ids: vector::new(), counter_names: vector::new() }
    }

    /// Take a snapshot of the current value of the counters into the provided
    /// valid PerfCounterValues storage. The values are populated such that:
    /// names()[i]'s value is (*values)[i]
    #[inline(always)]
    pub unsafe fn snapshot(&self, values: Ptr<PerfCounterValues>) -> bool {
        values.read(self.leader_ids.p()) == self.counter_ids.size()
    }

    #[inline]
    pub unsafe fn names(&self) -> Ptr<vector<string, allocator<string>>> { self.counter_names.p() }

    #[inline]
    pub unsafe fn num_counters(&self) -> usize { self.counter_names.size() }

    #[inline]
    pub unsafe fn with_counter_names(
        counter_names: Ptr<vector<string, allocator<string>>>,
        counter_ids: Ptr<vector<i32, allocator<i32>>>,
        leader_ids: Ptr<vector<i32, allocator<i32>>>,
    ) -> Self {
        Self {
            counter_ids: vector::new_move(counter_ids),
            leader_ids: vector::new_move(leader_ids),
            counter_names: vector::new_copy_vector(counter_names),
        }
    }
}

impl rt::Destroy for PerfCounters {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerfCounters) { PerfCounters::destroy(&*this) }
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
    pub unsafe fn destroy(&self) { self.counters.destroy(); }

    #[inline]
    pub unsafe fn num_counters(&self) -> usize { self.counters.num_counters() }

    #[inline]
    pub unsafe fn names(&self) -> Ptr<vector<string, allocator<string>>> { self.counters.names() }

    #[inline(always)]
    pub unsafe fn start(&self) -> bool {
        if self.num_counters() == 0 {
            return true;
        }
        // Tell the compiler to not move instructions above/below where we take
        // the snapshot.
        clobber_memory();
        self.m().valid_read &= self.counters.snapshot(self.start_values.p());
        clobber_memory();
        self.valid_read
    }

    #[inline(always)]
    pub unsafe fn stop(&self, measurements: Ptr<VectorStringPairF64>) -> bool {
        if self.num_counters() == 0 {
            return true;
        }
        // Tell the compiler to not move instructions above/below where we take
        // the snapshot.
        clobber_memory();
        self.m().valid_read &= self.counters.snapshot(self.end_values.p());
        clobber_memory();
        let mut i: usize = 0;
        while i < self.counters.names().size() {
            let mut measurement = self.end_values.index(i) as f64 - self.start_values.index(i) as f64;
            measurements.push_back(Ptr::to(
                &mut rt::scoped(pair::<string, f64>::with_u1_3(self.counters.names().index(i), measurement.p())).0,
            ));
            i += 1;
        }
        self.valid_read
    }
}

impl rt::Destroy for PerfCountersMeasurement {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerfCountersMeasurement) { PerfCountersMeasurement::destroy(&*this) }
}

impl PerfCounterValues {
    /// This reading is complex and as the goal of this class is to
    /// abstract away the intrincacies of the reading process, this is
    /// a better place for it
    pub unsafe fn read(&self, leaders: Ptr<vector<i32, allocator<i32>>>) -> usize {
        // Create a pointer for multiple reads
        let bufsize = self.values.size_2().wrapping_mul(size_of::<usize>());
        let mut ptr = self.values.data_mut().cast::<i8>();
        let mut size = bufsize;
        for lead in rt::values(leaders.begin().__i, leaders.end().__i) {
            let read_bytes = read(lead, ptr.raw() as *mut rt::c_void, size);
            if read_bytes >= size_of::<usize>() as isize {
                // Actual data bytes are all bytes minus initial padding
                let data_bytes = read_bytes as usize - size_of::<usize>();
                // This should be very cheap since it's in hot cache
                rt::memmove(ptr.cast::<rt::c_void>(), ptr.add(size_of::<usize>()).cast::<rt::c_void>(), data_bytes);
                // Increment our counters
                ptr = ptr.add(data_bytes);
                size = size.wrapping_sub(data_bytes);
            } else {
                let err = *__errno_location();
                shl_i8::<2>(
                    shl_2::<Ptr<i8>>(
                        shl_i8::<2>(
                            shl(
                                shl_i8::<8>(
                                    shl(
                                        shl_i8::<20>(
                                            get_error_log_instance(),
                                            Ptr::new(rt::literal(b"Error reading lead \0")),
                                        ),
                                        lead.p(),
                                    ),
                                    Ptr::new(rt::literal(b" errno:\0")),
                                ),
                                err.p(),
                            ),
                            Ptr::new(rt::literal(b" \0")),
                        ),
                        Ptr::to(&mut Ptr::new(strerror(err))),
                    ),
                    Ptr::new(rt::literal(b"\n\0")),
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
            *INITIALIZE_SUCCESS.start().m() = pfm_initialize() == 0;
            INITIALIZE_SUCCESS_GUARD.end();
        }
        *INITIALIZE_SUCCESS.p()
    }
}

/// Function-scope static gets initialized only once on first call.
pub static INITIALIZE_SUCCESS: rt::Late<bool> = rt::Late::zeroed();

pub static INITIALIZE_SUCCESS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PerfCounters {
    /// Check if the given counter is supported, if the app wants to
    /// check before passing
    pub unsafe fn is_counter_supported(name: Ptr<string>) -> bool {
        Self::initialize();
        let mut attr = rt::room!(perf_event_attr);
        rt::memset_inline(attr.p().cast::<rt::c_void>(), 0i32, size_of::<perf_event_attr>());
        let mut arg = rt::room!(pfm_perf_encode_arg_t);
        rt::memset_inline(arg.p().cast::<rt::c_void>(), 0i32, size_of::<pfm_perf_encode_arg_t>());
        arg.attr = attr.p();
        let mode: i32 = 8; // user mode only
        let ret_ = pfm_get_os_event_encoding(name.c_str(), mode, pfm_os_t::PFM_OS_PERF_EVENT_EXT, arg.p().cast());
        ret_ == 0
    }
}

pub unsafe fn query_cpupmu_types(ret: Ptr<OptionalUsizeVector>) {
    rt::scoped!(vector<usize, allocator<usize>>, types = vector::<usize, allocator<usize>>::new());
    let dir = Ptr::new(opendir(c"/sys/bus/event_source/devices".as_ptr()));
    if dir.is_null() {
        *ret.m() = OptionalUsizeVector::from_nullopt_t(NULLOPT);
        return;
    }
    loop {
        let ent = Ptr::new(readdir(dir.raw()));
        if ent.is_null() {
            break;
        }
        let name_str = string_view::from_value(ent.d_name.p().cast());
        let node_path = move |ret: Ptr<string>, node: Ptr<i8>| {
            rt::scoped!(
                string,
                t = string::with_value(c"/sys/bus/event_source/devices/".p(), rt::zeroed!(allocator<i8>))
            );
            rt::object!(string, t_2 = add_string(t.p(), ent.d_name.p().cast()));
            rt::object!(string, t_3 = add_string(t_2, c"/".p()));
            add_string(ret, t_3, node);
        };
        rt::local!(st, stat);
        if {
            rt::temp!(t, string);
            eq(name_str, string_view::of(c"cpu"))
                || eq(name_str, string_view::of(c"cpum_cf"))
                || crate::lib::x86_64_linux_gnu::sys::stat::stat(
                    ({
                        node_path(t.p(), c"cpus".p());
                        t.live()
                    })
                    .c_str()
                    .raw(),
                    st.raw(),
                ) == 0
                || *__errno_location() != 2
        } {
            let type_fd: i32 = {
                rt::temp!(t, string);
                node_path(t.p(), c"type".p());
                open64(t.live().c_str().raw(), 0)
            };
            if type_fd < 0 {
                closedir(dir.raw());
                *ret.m() = OptionalUsizeVector::from_nullopt_t(NULLOPT);
                return;
            }
            let mut type_str: [i8; 32] = [0; 32];
            let res = read(type_fd, type_str.p().raw() as *mut rt::c_void, rt::len(type_str.p()) - 1);
            close(type_fd);
            if res < 0 {
                closedir(dir.raw());
                *ret.m() = OptionalUsizeVector::from_nullopt_t(NULLOPT);
                return;
            }
            let mut type_: usize = 0;
            if rt::sscanf(type_str.p().cast::<i8>(), c"%lu".p(), rt::va!(type_.p())) != 1 {
                closedir(dir.raw());
                *ret.m() = OptionalUsizeVector::from_nullopt_t(NULLOPT);
                return;
            }
            types.push_back_copy_usize_2(type_);
        }
    }
    closedir(dir.raw());
    *ret.m() = OptionalUsizeVector::from_value(types.p());
}

pub unsafe fn get_pmu_types_for_event(ret: Ptr<vector<usize, allocator<usize>>>, attr: Ptr<perf_event_attr>) {
    // Replicate generic hardware events on all CPU PMUs.
    if attr.type_ == PERF_TYPE_HARDWARE && attr.config < PERF_COUNT_HW_MAX as u64 {
        rt::object!(OptionalUsizeVector, types = query_cpupmu_types());
        if types.to_bool() {
            *ret.m() = vector::new_copy((*types).deref_mut());
            return;
        }
    }
    *ret.m() = vector::from_initializer_list(initializer_list::<usize>::of(&[0]));
}

impl PerfCounters {
    /// Return a PerfCounters object ready to read the counters with the names
    /// specified. The values are user-mode only. The counter name format is
    /// implementation and OS specific.
    /// In case of failure, this method will in the worst case return an
    /// empty object whose state will still be valid.
    pub unsafe fn create(ret: Ptr<Self>, counter_names: Ptr<vector<string, allocator<string>>>) {
        if !counter_names.empty() {
            Self::initialize();
        }
        // Valid counters will populate these arrays but we start empty
        rt::scoped!(vector<string, allocator<string>>, valid_names = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<i32, allocator<i32>>, counter_ids = vector::<i32, allocator<i32>>::new());
        rt::scoped!(vector<i32, allocator<i32>>, leader_ids = vector::<i32, allocator<i32>>::new());
        // Resize to the maximum possible
        valid_names.reserve(counter_names.size());
        counter_ids.reserve(counter_names.size());
        let counter_mode: i32 = 8; // user mode only
        // Group leads will be assigned on demand. The idea is that once we cannot
        // create a counter descriptor, the reason is that this group has maxed out
        // so we set the group_id again to -1 and retry - giving the algorithm a
        // chance to create a new group leader to hold the next set of counters.
        let mut group_id: i32 = -1;
        // Loop through all performance counters
        let mut i: usize = 0;
        'outer: while i < counter_names.size() {
            'next: {
                // we are about to push into the valid names vector
                // check if we did not reach the maximum
                if valid_names.size() == PerfCounterValues::MAX_COUNTERS {
                    // Log a message if we maxed out and stop adding
                    shl_i8::<61>(
                        shl(
                            shl_i8::<6>(
                                shl::<usize>(
                                    shl_i8::<42>(
                                        shl(get_error_log_instance(), Ptr::to(&mut counter_names.size())),
                                        Ptr::new(rt::literal(b" counters were requested. The maximum is \0")),
                                    ),
                                    MAX_COUNTERS_STATIC.p(),
                                ),
                                Ptr::new(rt::literal(b" and \0")),
                            ),
                            Ptr::to(&mut valid_names.size()),
                        ),
                        Ptr::new(rt::literal(b" were already added. All remaining counters will be ignored\n\0")),
                    );
                    // stop the loop and return what we have already
                    break 'outer;
                }
                // Check if this name is empty
                let name = counter_names.index(i);
                if name.empty() {
                    shl_i8::<49>(
                        get_error_log_instance(),
                        Ptr::new(rt::literal(b"A performance counter name was the empty string\n\0")),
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
                    attr: Ptr::null(),
                    fstr: Ptr::null(),
                    size: 0,
                    idx: 0,
                    cpu: 0,
                    flags: 0,
                    pad0: 0,
                };
                arg.attr = attr.p();
                let pfm_get =
                    pfm_get_os_event_encoding(name.c_str(), counter_mode, pfm_os_t::PFM_OS_PERF_EVENT, arg.p().cast());
                if pfm_get != 0 {
                    shl_i8::<2>(
                        shl_string(
                            shl_i8::<35>(
                                get_error_log_instance(),
                                Ptr::new(rt::literal(b"Unknown performance counter name: \0")),
                            ),
                            name,
                        ),
                        Ptr::new(rt::literal(b"\n\0")),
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
                rt::object!(vector<usize, allocator<usize>>, range = get_pmu_types_for_event(attr.p()));
                for pmu in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    attr.config = ((pmu << 32) | base_config) as u64;
                    let mut id: i32 = -1;
                    while id < 0 {
                        // Retry syscall as it was interrupted often (b/64774091).
                        for _ in 0..NR_OF_SYSCALL_RETRIES {
                            id = perf_event_open(attr.p(), 0, -1, group_id, 0);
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
                        shl_i8::<12>(
                            shl_string(
                                shl_i8::<70>(
                                    get_error_log_instance(),
                                    Ptr::new(rt::literal(
                                        b"***WARNING** Failed to get a file descriptor for performance counter \0",
                                    )),
                                ),
                                name,
                            ),
                            Ptr::new(rt::literal(b". Ignoring\n\0")),
                        );
                        // We give up on this counter but try to keep going
                        // as the others would be fine
                        continue;
                    }
                    if group_id < 0 {
                        // This is a leader, store and assign it to the current file descriptor
                        leader_ids.push_back_copy(id);
                        group_id = id;
                    }
                    // This is a valid counter, add it to our descriptor's list
                    counter_ids.push_back_copy(id);
                    valid_names.push_back_copy_3(name);
                }
            }
            i += 1;
        }
        // Loop through all group leaders activating them
        // There is another option of starting ALL counters in a process but
        // that would be far reaching an intrusion. If the user is using PMCs
        // by themselves then this would have a side effect on them. It is
        // friendlier to loop through all groups individually.
        for lead in rt::values(leader_ids.begin_mut().__i, leader_ids.end_mut().__i) {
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
                shl_i8::<68>(
                    get_error_log_instance(),
                    Ptr::new(rt::literal(b"***WARNING*** Failed to start counters. Clearing out all counters.\n\0")),
                );
                // Close all performance counters
                for id in rt::values(counter_ids.begin_mut().__i, counter_ids.end_mut().__i) {
                    close(id);
                }
                // Return an empty object so our internal state is still good and
                // the process can continue normally without impact
                Self::no_counters(ret);
                return;
            }
        }
        *ret.m() = Self::with_counter_names(valid_names.p(), counter_ids.p(), leader_ids.p());
    }
}

pub const NR_OF_SYSCALL_RETRIES: usize = 5;

impl PerfCounters {
    pub unsafe fn close_counters(&self) {
        if self.counter_ids.empty() {
            return;
        }
        for lead in rt::values(self.leader_ids.begin().__i, self.leader_ids.end().__i) {
            ioctl(
                lead,
                ((0 << (0i32 + 8 + 8 + 14))
                    | ((b'$' as i32) << (0i32 + 8)) as u32
                    | (1 << 0)
                    | (0i32 << (0i32 + 8 + 8)) as u32) as usize,
            );
        }
        for fd in rt::values(self.counter_ids.begin().__i, self.counter_ids.end().__i) {
            close(fd);
        }
    }
}

impl PerfCountersMeasurement {
    pub unsafe fn construct(&self, counter_names: Ptr<vector<string, allocator<string>>>) {
        self.m().counters = PerfCounters::new();
        self.m().valid_read = true;
        self.start_values.construct(counter_names.size());
        self.end_values.construct(counter_names.size());
        rt::object!(t = PerfCounters::create(counter_names));
        self.counters.assign_move(t);
    }
}

impl PerfCounters {
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() != other {
            self.close_counters();
            self.counter_ids.assign_move(other.counter_ids.p());
            self.leader_ids.assign_move(other.leader_ids.p());
            self.counter_names.assign_move_move(other.counter_names.p());
        }
        self.p()
    }
}
