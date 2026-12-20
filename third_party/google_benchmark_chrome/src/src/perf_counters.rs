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
    __errno_location, close, closedir, ioctl, open64_a3272, opendir, pfm_get_os_event_encoding, pfm_initialize,
    readdir, strerror,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_vector_usize_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair_const_string_f64;
use crate::lib::__vector::vector::{vector_ElementOfImplCorpusType, vector_i32, vector_pair_string_f64, vector_string};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::linux::perf_event::{PERF_COUNT_HW_MAX, PERF_FORMAT_GROUP, PERF_TYPE_HARDWARE, perf_event_attr};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::x86_64_linux_gnu::bits::dirent::dirent;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::unistd::read;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::ClobberMemory;
use crate::third_party::google_benchmark_chrome::src::src::log::{
    GetErrorLogInstance, GetNullLogInstance, op_shl, op_shl_i32, op_shl_i8_ptr, op_shl_string, op_shl_usize,
};
use crate::third_party::libpfm4::src::include::perfmon::perf_event::perf_event_open;
use crate::third_party::libpfm4::src::include::perfmon::pfmlib::{PFM_OS_PERF_EVENT, PFM_OS_PERF_EVENT_EXT};
use crate::third_party::libpfm4::src::include::perfmon::pfmlib_perf_event::pfm_perf_encode_arg_t;

impl PerfCounterValues {
    /// This reading is complex and as the goal of this class is to
    /// abstract away the intrincacies of the reading process, this is
    /// a better place for it
    pub unsafe fn Read(this: *mut Self, leaders: *const vector_i32) -> usize {
        // Create a pointer for multiple reads
        let bufsize = __Cr_array_b7f31::<usize, 34>::__Cr_size_const_4e757(&raw const (*this).values_)
            .wrapping_mul(size_of::<usize>());
        let mut ptr = __Cr_array_b7f31::<usize, 34>::data(&raw mut (*this).values_) as *mut i8;
        let mut size = bufsize;
        for lead in rt::values(vector_i32::begin_const(leaders).__i_, vector_i32::end_const(leaders).__i_) {
            let read_bytes = read(lead, ptr as *mut rt::c_void, size);
            if read_bytes >= size_of::<usize>() as isize {
                // Actual data bytes are all bytes minus initial padding
                let data_bytes = (read_bytes as usize).wrapping_sub(size_of::<usize>());
                // This should be very cheap since it's in hot cache
                rt::memmove(ptr as *mut rt::c_void, ptr.add(size_of::<usize>()) as *const rt::c_void, data_bytes);
                // Increment our counters
                ptr = ptr.add(data_bytes);
                size = size.wrapping_sub(data_bytes);
            } else {
                let err = *__errno_location();
                op_shl::<2>(
                    op_shl_i8_ptr(
                        op_shl::<2>(
                            op_shl_i32(
                                op_shl::<8>(
                                    op_shl_i32(
                                        op_shl::<20>(
                                            GetErrorLogInstance(),
                                            c"Error reading lead ".as_ptr() as *const [i8; 20],
                                        ),
                                        &raw const lead,
                                    ),
                                    c" errno:".as_ptr() as *const [i8; 8],
                                ),
                                &raw const err,
                            ),
                            c" ".as_ptr() as *const [i8; 2],
                        ),
                        &strerror(err),
                    ),
                    c"\n".as_ptr() as *const [i8; 2],
                );
                return 0;
            }
        }
        bufsize.wrapping_sub(size) / size_of::<usize>()
    }
}

pub static PerfCounters_kSupported: rt::Const<bool> = rt::Const::new(true);

impl PerfCounters {
    /// Platform-specific implementations may choose to do some library
    /// initialization here.
    /// Initializes libpfm only on the first call.  Returns whether that single
    /// initialization was successful.
    pub unsafe fn Initialize() -> bool {
        // Function-scope static gets initialized only once on first call.
        if PerfCounters_Initialize_success_guard.begin() {
            *PerfCounters_Initialize_success.start() =
                PerfCounters_Initialize_Lambda::call(&PerfCounters_Initialize_Lambda { _empty: 0 });
            PerfCounters_Initialize_success_guard.end();
        }
        *PerfCounters_Initialize_success.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfCounters_Initialize_Lambda {
    pub _empty: u8,
}

impl PerfCounters_Initialize_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool { pfm_initialize() == 0 }
}

/// Function-scope static gets initialized only once on first call.
pub static PerfCounters_Initialize_success: rt::Late<bool> = rt::Late::zeroed();

pub static PerfCounters_Initialize_success_guard: rt::StaticGuard = rt::StaticGuard::new();

impl PerfCounters {
    /// Check if the given counter is supported, if the app wants to
    /// check before passing
    pub unsafe fn IsCounterSupported(name: *const basic_string<i8>) -> bool {
        Self::Initialize();
        let mut attr = rt::room!(perf_event_attr);
        rt::memset_inline(&raw mut attr as *mut rt::c_void, 0i32, size_of::<perf_event_attr>());
        let mut arg = rt::room!(pfm_perf_encode_arg_t);
        rt::memset_inline(&raw mut arg as *mut rt::c_void, 0i32, size_of::<pfm_perf_encode_arg_t>());
        arg.attr = &raw mut attr;
        let mode: i32 = 8; // user mode only
        let ret_ = pfm_get_os_event_encoding(
            <basic_string<i8>>::__Cr_c_str_const_e0295(name),
            mode,
            PFM_OS_PERF_EVENT_EXT,
            &raw mut arg as *mut rt::c_void,
        );
        ret_ == 0
    }
}

pub unsafe fn QueryCPUPMUTypes(
    ret: *mut __Cr_optional_695cf<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>,
) {
    let mut types = vector_ElementOfImplCorpusType::new();
    let _types = rt::guard(&raw mut types);
    let dir = opendir(c"/sys/bus/event_source/devices".as_ptr());
    if dir.is_null() {
        *ret = __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    loop {
        let mut ent = readdir(dir);
        if ent.is_null() {
            break;
        }
        let name_str =
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(&raw mut (*ent).d_name as *const i8);
        let node_path = QueryCPUPMUTypes_Lambda { ent: &raw mut ent };
        rt::local!(st, stat);
        if {
            rt::temp!(t_1, basic_string<i8>);
            op_eq_i8_char_traits_i8_1(
                name_str,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"cpu".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
            ) || op_eq_i8_char_traits_i8_1(
                name_str,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"cpum_cf".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ) || crate::lib::x86_64_linux_gnu::sys::stat::stat(
                <basic_string<i8>>::__Cr_c_str_const_e0295({
                    QueryCPUPMUTypes_Lambda::call(t_1.p(), &raw const node_path, c"cpus".as_ptr());
                    t_1.live()
                }),
                st,
            ) == 0
                || *__errno_location() != 2
        } {
            let type_fd: i32 = {
                rt::temp!(t_2, basic_string<i8>);
                QueryCPUPMUTypes_Lambda::call(t_2.p(), &raw const node_path, c"type".as_ptr());
                open64_a3272(<basic_string<i8>>::__Cr_c_str_const_e0295(t_2.live()), 0)
            };
            if type_fd < 0 {
                closedir(dir);
                *ret = __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            let mut type_str: [i8; 32] = [0; 32];
            let res = read(type_fd, &raw mut type_str as *mut rt::c_void, size_of::<[i8; 32]>() - 1);
            close(type_fd);
            if res < 0 {
                closedir(dir);
                *ret = __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            let mut type_: usize = 0;
            if rt::sscanf(&raw mut type_str as *const i8, c"%lu".as_ptr(), rt::va!(&raw mut type_)) != 1 {
                closedir(dir);
                *ret = __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut types, type_);
        }
    }
    closedir(dir);
    *ret = __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_new_T_389_1142f(&raw mut types);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryCPUPMUTypes_Lambda {
    pub ent: *mut *mut dirent,
}

impl QueryCPUPMUTypes_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, node: *const i8) {
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"/sys/bus/event_source/devices/".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        &raw mut (**(*this).ent).d_name as *const i8,
                    );
                    t_2.live()
                },
                c"/".as_ptr(),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), node);
        }
    }
}

pub unsafe fn GetPMUTypesForEvent(ret: *mut vector_ElementOfImplCorpusType, attr: *const perf_event_attr) {
    // Replicate generic hardware events on all CPU PMUs.
    if (*attr).type_ == PERF_TYPE_HARDWARE && (*attr).config < PERF_COUNT_HW_MAX as u64 {
        {
            rt::local!(types, __Cr_optional_695cf<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>);
            QueryCPUPMUTypes(types);
            let _types = rt::guard(types);
            if __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_to_bool_const_a5a8d(types) {
                vector_ElementOfImplCorpusType::__Cr_ctor_T_b7b0f(ret, __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_op_deref_6c06b(types));
                return;
            }
        }
    }
    vector_ElementOfImplCorpusType::__Cr_ctor_T_494ed(
        ret,
        initializer_list::<usize> { __begin_: &[0usize] as *const [usize; 1] as *const usize, __size_: 1 },
    );
}

impl PerfCounters {
    /// Return a PerfCounters object ready to read the counters with the names
    /// specified. The values are user-mode only. The counter name format is
    /// implementation and OS specific.
    /// In case of failure, this method will in the worst case return an
    /// empty object whose state will still be valid.
    pub unsafe fn Create(ret: *mut Self, counter_names: *const vector_string) {
        if !vector_string::empty(counter_names) {
            Self::Initialize();
        }
        // Valid counters will populate these arrays but we start empty
        let mut valid_names = vector_string::new();
        let _valid_names = rt::guard(&raw mut valid_names);
        let mut counter_ids = vector_i32::new();
        let _counter_ids = rt::guard(&raw mut counter_ids);
        let mut leader_ids = vector_i32::new();
        let _leader_ids = rt::guard(&raw mut leader_ids);
        // Resize to the maximum possible
        vector_string::__Cr_reserve_usize_4df19(&raw mut valid_names, vector_string::size(counter_names));
        vector_i32::__Cr_reserve_usize_4df19(&raw mut counter_ids, vector_string::size(counter_names));
        let kCounterMode: i32 = 8; // user mode only
        // Group leads will be assigned on demand. The idea is that once we cannot
        // create a counter descriptor, the reason is that this group has maxed out
        // so we set the group_id again to -1 and retry - giving the algorithm a
        // chance to create a new group leader to hold the next set of counters.
        let mut group_id: i32 = -1;
        // Loop through all performance counters
        let mut i: usize = 0;
        'outer: while i < vector_string::size(counter_names) {
            'next: {
                // we are about to push into the valid names vector
                // check if we did not reach the maximum
                if vector_string::size(&raw const valid_names) == PerfCounterValues::kMaxCounters {
                    // Log a message if we maxed out and stop adding
                    op_shl::<61>(
                        op_shl_usize(
                            op_shl::<6>(
                                op_shl_usize(
                                    op_shl::<42>(
                                        op_shl_usize(GetErrorLogInstance(), &vector_string::size(counter_names)),
                                        c" counters were requested. The maximum is ".as_ptr() as *const [i8; 42],
                                    ),
                                    PerfCounterValues_kMaxCounters_.p(),
                                ),
                                c" and ".as_ptr() as *const [i8; 6],
                            ),
                            &vector_string::size(&raw const valid_names),
                        ),
                        c" were already added. All remaining counters will be ignored\n".as_ptr() as *const [i8; 61],
                    );
                    // stop the loop and return what we have already
                    break 'outer;
                }
                // Check if this name is empty
                let name = vector_string::op_index_const(counter_names, i);
                if <basic_string<i8>>::__Cr_empty_const_672c8(name) {
                    op_shl::<49>(
                        GetErrorLogInstance(),
                        c"A performance counter name was the empty string\n".as_ptr() as *const [i8; 49],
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
                    <basic_string<i8>>::__Cr_c_str_const_e0295(name),
                    kCounterMode,
                    PFM_OS_PERF_EVENT,
                    &raw mut arg as *mut rt::c_void,
                );
                if pfm_get != 0 {
                    op_shl::<2>(
                        op_shl_string(
                            op_shl::<35>(
                                GetErrorLogInstance(),
                                c"Unknown performance counter name: ".as_ptr() as *const [i8; 35],
                            ),
                            name,
                        ),
                        c"\n".as_ptr() as *const [i8; 2],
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
                    rt::local!(range_1, vector_ElementOfImplCorpusType);
                    GetPMUTypesForEvent(range_1, &raw const attr);
                    let _range_1 = rt::guard(range_1);
                    for pmu in rt::values(
                        vector_ElementOfImplCorpusType::begin(range_1).__i_,
                        vector_ElementOfImplCorpusType::end(range_1).__i_,
                    ) {
                        attr.config = ((pmu << 32) | base_config) as u64;
                        let mut id: i32 = -1;
                        while id < 0 {
                            // Retry syscall as it was interrupted often (b/64774091).
                            for _ in 0..PerfCounters_Create_kNrOfSyscallRetries {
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
                            op_shl::<12>(
                                op_shl_string(
                                    op_shl::<70>(
                                        GetErrorLogInstance(),
                                        c"***WARNING** Failed to get a file descriptor for performance counter "
                                            .as_ptr() as *const [i8; 70],
                                    ),
                                    name,
                                ),
                                c". Ignoring\n".as_ptr() as *const [i8; 12],
                            );
                            // We give up on this counter but try to keep going
                            // as the others would be fine
                            continue;
                        }
                        if group_id < 0 {
                            // This is a leader, store and assign it to the current file descriptor
                            vector_i32::__Cr_push_back_T_7444b(&raw mut leader_ids, id);
                            group_id = id;
                        }
                        // This is a valid counter, add it to our descriptor's list
                        vector_i32::__Cr_push_back_T_7444b(&raw mut counter_ids, id);
                        vector_string::__Cr_push_back_string_ref_ccded(&raw mut valid_names, name);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        // Loop through all group leaders activating them
        // There is another option of starting ALL counters in a process but
        // that would be far reaching an intrusion. If the user is using PMCs
        // by themselves then this would have a side effect on them. It is
        // friendlier to loop through all groups individually.
        for lead in rt::values(vector_i32::begin(&raw mut leader_ids).__i_, vector_i32::end(&raw mut leader_ids).__i_) {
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
                op_shl::<68>(
                    GetErrorLogInstance(),
                    c"***WARNING*** Failed to start counters. Clearing out all counters.\n".as_ptr() as *const [i8; 68],
                );
                // Close all performance counters
                for id in
                    rt::values(vector_i32::begin(&raw mut counter_ids).__i_, vector_i32::end(&raw mut counter_ids).__i_)
                {
                    close(id);
                }
                // Return an empty object so our internal state is still good and
                // the process can continue normally without impact
                Self::NoCounters(ret);
                return;
            }
        }
        Self::ctor(ret, &raw const valid_names, &raw mut counter_ids, &raw mut leader_ids);
    }
}

pub const PerfCounters_Create_kNrOfSyscallRetries: usize = 5;

impl PerfCounters {
    pub unsafe fn CloseCounters(this: *const Self) {
        if vector_i32::empty(&raw const (*this).counter_ids_) {
            return;
        }
        for lead in rt::values(
            vector_i32::begin_const(&raw const (*this).leader_ids_).__i_,
            vector_i32::end_const(&raw const (*this).leader_ids_).__i_,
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
            vector_i32::begin_const(&raw const (*this).counter_ids_).__i_,
            vector_i32::end_const(&raw const (*this).counter_ids_).__i_,
        ) {
            close(fd);
        }
    }
}

impl PerfCountersMeasurement {
    pub unsafe fn ctor(this: *mut Self, counter_names: *const vector_string) {
        (*this).counters_ = PerfCounters::new();
        (*this).valid_read_ = true;
        PerfCounterValues::ctor(&raw mut (*this).start_values_, vector_string::size(counter_names));
        PerfCounterValues::ctor(&raw mut (*this).end_values_, vector_string::size(counter_names));
        {
            rt::temp!(t_1, PerfCounters);
            PerfCounters::Create(t_1.p(), counter_names);
            PerfCounters::op_assign(&raw mut (*this).counters_, t_1.live());
        }
    }
}

impl PerfCounters {
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            Self::CloseCounters(this);
            vector_i32::__Cr_op_assign_T_3184f(&raw mut (*this).counter_ids_, &raw mut (*other).counter_ids_);
            vector_i32::__Cr_op_assign_T_3184f(&raw mut (*this).leader_ids_, &raw mut (*other).leader_ids_);
            vector_string::__Cr_op_assign_vector_string_ref_03688(
                &raw mut (*this).counter_names_,
                &raw mut (*other).counter_names_,
            );
        }
        this
    }
}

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
    pub values_: __Cr_array_b7f31<usize, 34>,
    pub nr_counters_: usize,
}

impl PerfCounterValues {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, nr_counters: usize) {
        (*this).nr_counters_ = nr_counters;
        GetNullLogInstance();
    }

    /// We are reading correctly now so the values don't need to skip padding
    #[inline]
    pub unsafe fn op_index(this: *const Self, pos: usize) -> usize {
        *__Cr_array_b7f31::<usize, 34>::op_index_const(&raw const (*this).values_, pos)
    }

    /// Increased the maximum to 32 only since the buffer
    /// is std::array<> backed
    pub const kMaxCounters: usize = 32;
}

pub static PerfCounterValues_kMaxCounters_: rt::Const<usize> = rt::Const::new(PerfCounterValues::kMaxCounters);

/// Collect PMU counters. The object, once constructed, is ready to be used by
/// calling read(). PMU counter collection is enabled from the time create() is
/// called, to obtain the object, until the object's destructor is called.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfCounters {
    pub counter_ids_: vector_i32,
    pub leader_ids_: vector_i32,
    pub counter_names_: vector_string,
}

impl rt::Destroy for PerfCounters {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerfCounters) { PerfCounters::dtor(this) }
}

impl PerfCounters {
    /// Returns an empty object
    #[inline]
    pub unsafe fn NoCounters(ret: *mut Self) { *ret = Self::new(); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::CloseCounters(this);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).counter_names_);
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).leader_ids_);
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).counter_ids_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { counter_ids_: vector_i32::new(), leader_ids_: vector_i32::new(), counter_names_: vector_string::new() }
    }

    /// Take a snapshot of the current value of the counters into the provided
    /// valid PerfCounterValues storage. The values are populated such that:
    /// names()[i]'s value is (*values)[i]
    #[inline(always)]
    pub unsafe fn Snapshot(this: *const Self, values: *mut PerfCounterValues) -> bool {
        PerfCounterValues::Read(values, &raw const (*this).leader_ids_)
            == vector_i32::size(&raw const (*this).counter_ids_)
    }

    #[inline]
    pub unsafe fn names(this: *const Self) -> *const vector_string { &raw const (*this).counter_names_ }

    #[inline]
    pub unsafe fn num_counters(this: *const Self) -> usize { vector_string::size(&raw const (*this).counter_names_) }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        counter_names: *const vector_string,
        counter_ids: *mut vector_i32,
        leader_ids: *mut vector_i32,
    ) {
        (*this).counter_ids_ = vector_i32::__Cr_new_T_8c437(counter_ids);
        (*this).leader_ids_ = vector_i32::__Cr_new_T_8c437(leader_ids);
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).counter_names_, counter_names);
    }
}

/// Typical usage of the above primitives.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerfCountersMeasurement {
    pub counters_: PerfCounters,
    pub valid_read_: bool,
    pub start_values_: PerfCounterValues,
    pub end_values_: PerfCounterValues,
}

impl rt::Destroy for PerfCountersMeasurement {
    #[inline(always)]
    unsafe fn destroy(this: *mut PerfCountersMeasurement) { PerfCountersMeasurement::dtor(this) }
}

impl PerfCountersMeasurement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PerfCounters::dtor(&raw mut (*this).counters_); }

    #[inline]
    pub unsafe fn num_counters(this: *const Self) -> usize { PerfCounters::num_counters(&raw const (*this).counters_) }

    #[inline]
    pub unsafe fn names(this: *const Self) -> *const vector_string { PerfCounters::names(&raw const (*this).counters_) }

    #[inline(always)]
    pub unsafe fn Start(this: *mut Self) -> bool {
        if Self::num_counters(this) == 0 {
            return true;
        }
        // Tell the compiler to not move instructions above/below where we take
        // the snapshot.
        ClobberMemory();
        (*this).valid_read_ &= PerfCounters::Snapshot(&raw const (*this).counters_, &raw mut (*this).start_values_);
        ClobberMemory();
        (*this).valid_read_
    }

    #[inline(always)]
    pub unsafe fn Stop(this: *mut Self, measurements: *mut vector_pair_string_f64) -> bool {
        if Self::num_counters(this) == 0 {
            return true;
        }
        // Tell the compiler to not move instructions above/below where we take
        // the snapshot.
        ClobberMemory();
        (*this).valid_read_ &= PerfCounters::Snapshot(&raw const (*this).counters_, &raw mut (*this).end_values_);
        ClobberMemory();
        let mut i: usize = 0;
        while i < vector_string::size(PerfCounters::names(&raw const (*this).counters_)) {
            let mut measurement = PerfCounterValues::op_index(&raw const (*this).end_values_, i) as f64
                - PerfCounterValues::op_index(&raw const (*this).start_values_, i) as f64;
            {
                rt::temp!(t_1, pair_const_string_f64);
                pair_const_string_f64::__Cr_ctor_string_ref_T_155_d60c1(
                    t_1.p(),
                    vector_string::op_index_const(PerfCounters::names(&raw const (*this).counters_), i),
                    &raw mut measurement,
                );
                vector_pair_string_f64::push_back_pair_string_f64_ref(measurements, t_1.live());
            }
            i = i.wrapping_add(1);
        }
        (*this).valid_read_
    }
}
