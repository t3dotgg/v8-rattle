// SPDX-License-Identifier: GPL-2.0 WITH Linux-syscall-note
//
//
// Performance events:
//
//    Copyright (C) 2008-2009, Thomas Gleixner <tglx@linutronix.de>
//    Copyright (C) 2008-2011, Red Hat, Inc., Ingo Molnar
//    Copyright (C) 2008-2011, Red Hat, Inc., Peter Zijlstra
//
// Data type definitions, declarations, prototypes.
//
//    Started by: Thomas Gleixner and Ingo Molnar
//
// For licencing details see kernel-base/COPYING
//
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/linux/perf_event.h

use rt::{Place as _, Ptr, Text as _};

// User-space ABI bits:

/// attr.type
pub type perf_type_id = u32;
pub const PERF_TYPE_HARDWARE: perf_type_id = 0;
pub const PERF_TYPE_SOFTWARE: perf_type_id = 1;
pub const PERF_TYPE_TRACEPOINT: perf_type_id = 2;
pub const PERF_TYPE_HW_CACHE: perf_type_id = 3;
pub const PERF_TYPE_RAW: perf_type_id = 4;
pub const PERF_TYPE_BREAKPOINT: perf_type_id = 5;
pub const PERF_TYPE_MAX: perf_type_id = 6;

// attr.config layout for type PERF_TYPE_HARDWARE and PERF_TYPE_HW_CACHE
// PERF_TYPE_HARDWARE:			0xEEEEEEEE000000AA
// 					AA: hardware event ID
// 					EEEEEEEE: PMU type ID
// PERF_TYPE_HW_CACHE:			0xEEEEEEEE00DDCCBB
// 					BB: hardware cache ID
// 					CC: hardware cache op ID
// 					DD: hardware cache op result ID
// 					EEEEEEEE: PMU type ID
// If the PMU type ID is 0, the PERF_TYPE_RAW will be applied.

/// Generalized performance event event_id types, used by the
/// attr.event_id parameter of the sys_perf_event_open()
/// syscall:
pub type perf_hw_id = u32;
/// Common hardware events, generalized by the kernel:
pub const PERF_COUNT_HW_CPU_CYCLES: perf_hw_id = 0;
pub const PERF_COUNT_HW_INSTRUCTIONS: perf_hw_id = 1;
pub const PERF_COUNT_HW_CACHE_REFERENCES: perf_hw_id = 2;
pub const PERF_COUNT_HW_CACHE_MISSES: perf_hw_id = 3;
pub const PERF_COUNT_HW_BRANCH_INSTRUCTIONS: perf_hw_id = 4;
pub const PERF_COUNT_HW_BRANCH_MISSES: perf_hw_id = 5;
pub const PERF_COUNT_HW_BUS_CYCLES: perf_hw_id = 6;
pub const PERF_COUNT_HW_STALLED_CYCLES_FRONTEND: perf_hw_id = 7;
pub const PERF_COUNT_HW_STALLED_CYCLES_BACKEND: perf_hw_id = 8;
pub const PERF_COUNT_HW_REF_CPU_CYCLES: perf_hw_id = 9;
pub const PERF_COUNT_HW_MAX: perf_hw_id = 10;

/// The format of the data returned by read() on a perf event fd,
/// as specified by attr.read_format:
///
/// struct read_format {
/// 	{ u64		value;
/// 	  { u64		time_enabled; } && PERF_FORMAT_TOTAL_TIME_ENABLED
/// 	  { u64		time_running; } && PERF_FORMAT_TOTAL_TIME_RUNNING
/// 	  { u64		id;           } && PERF_FORMAT_ID
/// 	  { u64		lost;         } && PERF_FORMAT_LOST
/// 	} && !PERF_FORMAT_GROUP
///
/// 	{ u64		nr;
/// 	  { u64		time_enabled; } && PERF_FORMAT_TOTAL_TIME_ENABLED
/// 	  { u64		time_running; } && PERF_FORMAT_TOTAL_TIME_RUNNING
/// 	  { u64		value;
/// 	    { u64	id;           } && PERF_FORMAT_ID
/// 	    { u64	lost;         } && PERF_FORMAT_LOST
/// 	  }		cntr[nr];
/// 	} && PERF_FORMAT_GROUP
/// };
pub type perf_event_read_format = u32;
pub const PERF_FORMAT_TOTAL_TIME_ENABLED: perf_event_read_format = 1 << 0;
pub const PERF_FORMAT_TOTAL_TIME_RUNNING: perf_event_read_format = 1 << 1;
pub const PERF_FORMAT_ID: perf_event_read_format = 1 << 2;
pub const PERF_FORMAT_GROUP: perf_event_read_format = 1 << 3;
pub const PERF_FORMAT_LOST: perf_event_read_format = 1 << 4;
pub const PERF_FORMAT_MAX: perf_event_read_format = 1 << 5;

// add: sample_stack_user

/// Hardware event_id to monitor via a performance monitoring event:
///
/// @sample_max_stack: Max number of frame pointers in a callchain,
/// 		      should be < /proc/sys/kernel/perf_event_max_stack
#[repr(C)]
#[derive(Clone, Copy)]
pub struct perf_event_attr {
    /// Major type: hardware/software/tracepoint/etc.
    pub type_: u32,
    /// Size of the attr structure, for fwd/bwd compat.
    pub size: u32,
    /// Type specific configuration information.
    pub config: u64,
    pub sample_period: u64,
    pub sample_type: u64,
    pub read_format: u64,
    pub bits_40: u32,
    pub bits_44: u32,
    pub wakeup_events: u32,
    pub bp_type: u32,
    pub bp_addr: u64,
    pub bp_len: u64,
    /// enum perf_branch_sample_type
    pub branch_sample_type: u64,
    /// Defines set of user regs to dump on samples.
    /// See asm/perf_regs.h for details.
    pub sample_regs_user: u64,
    /// Defines size of the user stack to dump on samples.
    pub sample_stack_user: u32,
    pub clockid: i32,
    /// Defines set of regs to dump for each sample
    /// state captured on:
    /// - precise = 0: PMU interrupt
    /// - precise > 0: sampled instruction
    ///
    /// See asm/perf_regs.h for details.
    pub sample_regs_intr: u64,
    /// Wakeup watermark for AUX area
    pub aux_watermark: u32,
    pub sample_max_stack: u16,
    pub __reserved_2: u16,
    pub aux_sample_size: u32,
    pub __reserved_3: u32,
    /// User provided data if sigtrap=1, passed back to user via
    /// siginfo_t::si_perf_data, e.g. to permit user to identify the event.
    /// Note, siginfo_t::si_perf_data is long-sized, and sig_data will be
    /// truncated accordingly on 32 bit architectures.
    pub sig_data: u64,
}

impl perf_event_attr {
    #[inline(always)]
    pub unsafe fn sample_freq(&self) -> Ptr<u64> { Ptr::new(&raw const self.sample_period as *mut u64) }

    /// bytes before wakeup
    #[inline(always)]
    pub unsafe fn wakeup_watermark(&self) -> Ptr<u32> { Ptr::new(&raw const self.wakeup_events as *mut u32) }

    /// for perf_kprobe
    #[inline(always)]
    pub unsafe fn kprobe_func(&self) -> Ptr<u64> { Ptr::new(&raw const self.bp_addr as *mut u64) }

    /// for perf_uprobe
    #[inline(always)]
    pub unsafe fn uprobe_path(&self) -> Ptr<u64> { Ptr::new(&raw const self.bp_addr as *mut u64) }

    /// extension of config
    #[inline(always)]
    pub unsafe fn config1(&self) -> Ptr<u64> { Ptr::new(&raw const self.bp_addr as *mut u64) }

    /// when kprobe_func == NULL
    #[inline(always)]
    pub unsafe fn kprobe_addr(&self) -> Ptr<u64> { Ptr::new(&raw const self.bp_len as *mut u64) }

    /// for perf[k,u]probe
    #[inline(always)]
    pub unsafe fn probe_offset(&self) -> Ptr<u64> { Ptr::new(&raw const self.bp_len as *mut u64) }

    /// extension of config1
    #[inline(always)]
    pub unsafe fn config2(&self) -> Ptr<u64> { Ptr::new(&raw const self.bp_len as *mut u64) }

    /// off by default
    #[inline(always)]
    pub unsafe fn disabled(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 0, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_disabled(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 0, 1, value as u32)
    }

    /// children inherit it
    #[inline(always)]
    pub unsafe fn inherit(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 1, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_inherit(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 1, 1, value as u32)
    }

    /// must always be on PMU
    #[inline(always)]
    pub unsafe fn pinned(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 2, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_pinned(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 2, 1, value as u32)
    }

    /// only group on PMU
    #[inline(always)]
    pub unsafe fn exclusive(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 3, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_exclusive(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 3, 1, value as u32)
    }

    /// don't count user
    #[inline(always)]
    pub unsafe fn exclude_user(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 4, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_exclude_user(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 4, 1, value as u32)
    }

    /// ditto kernel
    #[inline(always)]
    pub unsafe fn exclude_kernel(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 5, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_exclude_kernel(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 5, 1, value as u32)
    }

    /// ditto hypervisor
    #[inline(always)]
    pub unsafe fn exclude_hv(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 6, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_exclude_hv(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 6, 1, value as u32)
    }

    /// don't count when idle
    #[inline(always)]
    pub unsafe fn exclude_idle(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 7, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_exclude_idle(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 7, 1, value as u32)
    }

    /// include mmap data
    #[inline(always)]
    pub unsafe fn mmap(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 8, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_mmap(&self, value: u64) { rt::bits_set((&raw const self.bits_40).cast_mut(), 8, 1, value as u32) }

    /// include comm data
    #[inline(always)]
    pub unsafe fn comm(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 9, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_comm(&self, value: u64) { rt::bits_set((&raw const self.bits_40).cast_mut(), 9, 1, value as u32) }

    /// use freq, not period
    #[inline(always)]
    pub unsafe fn freq(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 10, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_freq(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 10, 1, value as u32)
    }

    /// per task counts
    #[inline(always)]
    pub unsafe fn inherit_stat(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 11, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_inherit_stat(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 11, 1, value as u32)
    }

    /// next exec enables
    #[inline(always)]
    pub unsafe fn enable_on_exec(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 12, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_enable_on_exec(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 12, 1, value as u32)
    }

    /// trace fork/exit
    #[inline(always)]
    pub unsafe fn task(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 13, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_task(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 13, 1, value as u32)
    }

    /// wakeup_watermark
    #[inline(always)]
    pub unsafe fn watermark(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 14, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_watermark(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 14, 1, value as u32)
    }

    /// skid constraint
    #[inline(always)]
    pub unsafe fn precise_ip(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 15, 2) as u64 }

    #[inline(always)]
    pub unsafe fn set_precise_ip(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 15, 2, value as u32)
    }

    /// non-exec mmap data
    #[inline(always)]
    pub unsafe fn mmap_data(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 17, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_mmap_data(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 17, 1, value as u32)
    }

    /// sample_type all events
    #[inline(always)]
    pub unsafe fn sample_id_all(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 18, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_sample_id_all(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 18, 1, value as u32)
    }

    /// don't count in host
    #[inline(always)]
    pub unsafe fn exclude_host(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 19, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_exclude_host(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 19, 1, value as u32)
    }

    /// don't count in guest
    #[inline(always)]
    pub unsafe fn exclude_guest(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 20, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_exclude_guest(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 20, 1, value as u32)
    }

    /// exclude kernel callchains
    #[inline(always)]
    pub unsafe fn exclude_callchain_kernel(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 21, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_exclude_callchain_kernel(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 21, 1, value as u32)
    }

    /// exclude user callchains
    #[inline(always)]
    pub unsafe fn exclude_callchain_user(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 22, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_exclude_callchain_user(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 22, 1, value as u32)
    }

    /// include mmap with inode data
    #[inline(always)]
    pub unsafe fn mmap2(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 23, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_mmap2(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 23, 1, value as u32)
    }

    /// flag comm events that are due to an exec
    #[inline(always)]
    pub unsafe fn comm_exec(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 24, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_comm_exec(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 24, 1, value as u32)
    }

    /// use @clockid for time fields
    #[inline(always)]
    pub unsafe fn use_clockid(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 25, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_use_clockid(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 25, 1, value as u32)
    }

    /// context switch data
    #[inline(always)]
    pub unsafe fn context_switch(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 26, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_context_switch(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 26, 1, value as u32)
    }

    /// Write ring buffer from end to beginning
    #[inline(always)]
    pub unsafe fn write_backward(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 27, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_write_backward(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 27, 1, value as u32)
    }

    /// include namespaces data
    #[inline(always)]
    pub unsafe fn namespaces(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 28, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_namespaces(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 28, 1, value as u32)
    }

    /// include ksymbol events
    #[inline(always)]
    pub unsafe fn ksymbol(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 29, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_ksymbol(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 29, 1, value as u32)
    }

    /// include bpf events
    #[inline(always)]
    pub unsafe fn bpf_event(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 30, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_bpf_event(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 30, 1, value as u32)
    }

    /// generate AUX records instead of events
    #[inline(always)]
    pub unsafe fn aux_output(&self) -> u64 { rt::bits_get(&raw const self.bits_40, 31, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_aux_output(&self, value: u64) {
        rt::bits_set((&raw const self.bits_40).cast_mut(), 31, 1, value as u32)
    }

    /// include cgroup events
    #[inline(always)]
    pub unsafe fn cgroup(&self) -> u64 { rt::bits_get(&raw const self.bits_44, 0, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_cgroup(&self, value: u64) {
        rt::bits_set((&raw const self.bits_44).cast_mut(), 0, 1, value as u32)
    }

    /// include text poke events
    #[inline(always)]
    pub unsafe fn text_poke(&self) -> u64 { rt::bits_get(&raw const self.bits_44, 1, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_text_poke(&self, value: u64) {
        rt::bits_set((&raw const self.bits_44).cast_mut(), 1, 1, value as u32)
    }

    /// use build id in mmap2 events
    #[inline(always)]
    pub unsafe fn build_id(&self) -> u64 { rt::bits_get(&raw const self.bits_44, 2, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_build_id(&self, value: u64) {
        rt::bits_set((&raw const self.bits_44).cast_mut(), 2, 1, value as u32)
    }

    /// children only inherit if cloned with CLONE_THREAD
    #[inline(always)]
    pub unsafe fn inherit_thread(&self) -> u64 { rt::bits_get(&raw const self.bits_44, 3, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_inherit_thread(&self, value: u64) {
        rt::bits_set((&raw const self.bits_44).cast_mut(), 3, 1, value as u32)
    }

    /// event is removed from task on exec
    #[inline(always)]
    pub unsafe fn remove_on_exec(&self) -> u64 { rt::bits_get(&raw const self.bits_44, 4, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_remove_on_exec(&self, value: u64) {
        rt::bits_set((&raw const self.bits_44).cast_mut(), 4, 1, value as u32)
    }

    /// send synchronous SIGTRAP on event
    #[inline(always)]
    pub unsafe fn sigtrap(&self) -> u64 { rt::bits_get(&raw const self.bits_44, 5, 1) as u64 }

    #[inline(always)]
    pub unsafe fn set_sigtrap(&self, value: u64) {
        rt::bits_set((&raw const self.bits_44).cast_mut(), 5, 1, value as u32)
    }

    #[inline(always)]
    pub unsafe fn __reserved_1(&self) -> u64 { rt::bits_get(&raw const self.bits_44, 6, 26) as u64 }

    #[inline(always)]
    pub unsafe fn set___reserved_1(&self, value: u64) {
        rt::bits_set((&raw const self.bits_44).cast_mut(), 6, 26, value as u32)
    }
}
