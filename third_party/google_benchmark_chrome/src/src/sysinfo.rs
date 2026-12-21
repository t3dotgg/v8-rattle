// Copyright 2015 Google Inc. All rights reserved.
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
// From third_party/google_benchmark_chrome/src/src/sysinfo.cc

use std::ptr;
use crate::copies::lib::istream::{getline, istream};
use crate::imports::{__errno_location, cerr, exit, gethostname, getloadavg, personality, strerror, sysconf};
use crate::lib::bitset::{__bitset_1, bitset};
use crate::lib::ctype::tolower;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::ostream::{flush_plain, ostream, print_i8, print_str, print_string};
use crate::lib::string::{add_str_copy, eq_str, string};
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_NPROCESSORS_ONLN;
use crate::lib::x86_64_linux_gnu::sys::personality::ADDR_NO_RANDOMIZE;
use crate::src::copies::lib::istream::shr;
use crate::test_::benchmarks::cpp::copies::lib::algorithm::equal;
use crate::test_::benchmarks::cpp::copies::lib::random::minstd_rand;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{
    CPUInfo, CPUInfoScaling, CacheInfo, SystemInfo, SystemInfoASLR,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::do_not_optimize;
use crate::third_party::google_benchmark_chrome::src::src::cycleclock::now;
use crate::third_party::google_benchmark_chrome::src::src::string_util::{str_cat, str_cat_i32, str_cat_i8};
use crate::third_party::google_benchmark_chrome::src::src::timers::chrono_clock_now;
use crate::third_party::libc__::src::src::string::{stod, stoul};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn print_imp(out: Ptr<ostream>) { print_i8(out, b'\n' as i8); }

pub unsafe fn print_imp_with_value_ostream_i8(out: Ptr<ostream>, f: Ptr<i8>) {
    print_str(out, f);
    print_imp(out);
}

pub unsafe fn print_imp_with_value<const N: usize>(out: Ptr<ostream>, f: Ptr<[i8; N]>) {
    print_str(out, f.cast());
    print_imp(out);
}

pub unsafe fn print_imp_with_value_string_i8<const N: usize, const M: usize>(
    out: Ptr<ostream>,
    f: Ptr<[i8; N]>,
    rest: Ptr<string>,
    rest_2: Ptr<[i8; M]>,
) {
    print_str(out, f.cast());
    print_imp_with_value_i8_array(out, rest, rest_2);
}

pub unsafe fn print_imp_with_value_string_ostream(out: Ptr<ostream>, f: Ptr<[i8; 43]>, rest: Ptr<string>) {
    print_str(out, f.cast());
    print_imp_with_value_ostream_string(out, rest);
}

pub unsafe fn print_imp_with_value_i8_ptr(out: Ptr<ostream>, f: Ptr<[i8; 50]>, rest: Ptr<Ptr<i8>>) {
    print_str(out, f.cast());
    print_imp_with_value_ostream_i8(out, *rest);
}

pub unsafe fn print_imp_with_value_i8_array<const N: usize>(out: Ptr<ostream>, f: Ptr<string>, rest: Ptr<[i8; N]>) {
    print_string(out, f);
    print_imp_with_value(out, rest);
}

pub unsafe fn print_imp_with_value_ostream_string(out: Ptr<ostream>, f: Ptr<string>) {
    print_string(out, f);
    print_imp(out);
}

rt::forward!(Ptr<ostream> as PrintImp<43, string, Ptr<[i8; 43]>, Ptr<string>>: print_imp(out: Self, f: Ptr<[i8; 43]>, rest: Ptr<string>) = print_imp_with_value_string_ostream);
rt::forward!(Ptr<ostream> as PrintImp<50, Ptr<i8>, Ptr<[i8; 50]>, Ptr<i8>>: print_imp(out: Self, f: Ptr<[i8; 50]>, rest: Ptr<Ptr<i8>>) = print_imp_with_value_i8_ptr);

pub trait PrintImp<const N: usize, T, First, Rest0>: Sized {
    unsafe fn print_imp(out: Ptr<ostream>, f: First, rest: Ptr<T>);
}

pub unsafe fn print_error_and_die<const N: usize, const M: usize>(
    args: Ptr<[i8; N]>,
    args_2: Ptr<string>,
    args_3: Ptr<[i8; M]>,
) -> ! {
    print_imp_with_value_string_i8(cerr.p(), args, args_2, args_3);
    cerr.p().shl(Some(flush_plain));
    exit(1)
}

pub unsafe fn print_error_and_die_i8<const N: usize>(args: Ptr<[i8; N]>) -> ! {
    print_imp_with_value(cerr.p(), args);
    cerr.p().shl(Some(flush_plain));
    exit(1)
}

pub unsafe fn print_error_and_die_2<const N: usize, T: Copy, U: Copy>(args: Ptr<[i8; N]>, args_2: Ptr<T>) -> !
where
    Ptr<ostream>: PrintImp<N, T, Ptr<[i8; N]>, Ptr<U>>,
{
    <Ptr<ostream> as PrintImp<N, T, Ptr<[i8; N]>, Ptr<U>>>::print_imp(cerr.p(), args, args_2);
    cerr.p().shl(Some(flush_plain));
    exit(1)
}

pub unsafe fn read_from_file_i32(fname: Ptr<string>, arg: Ptr<i32>) -> bool {
    *arg.m() = 0;
    rt::object!(f = ifstream::construct_with_value(fname.c_str(), ios_base::IN));
    if !f.is_open() {
        return false;
    }
    f.cast::<istream>().shr_i32(arg);
    rt::virtual_base::<ifstream, ios>(f, -3).good()
}

pub unsafe fn read_from_file_isize(fname: Ptr<string>, arg: Ptr<isize>) -> bool {
    *arg.m() = 0;
    rt::object!(f = ifstream::construct_with_value(fname.c_str(), ios_base::IN));
    if !f.is_open() {
        return false;
    }
    f.cast::<istream>().shr(arg);
    rt::virtual_base::<ifstream, ios>(f, -3).good()
}

pub unsafe fn read_from_file_string(fname: Ptr<string>, arg: Ptr<string>) -> bool {
    arg.assign_move(Ptr::to(&mut rt::scoped(string::new()).0));
    rt::object!(f = ifstream::construct_with_value(fname.c_str(), ios_base::IN));
    if !f.is_open() {
        return false;
    }
    shr(f.cast(), arg);
    rt::virtual_base::<ifstream, ios>(f, -3).good()
}

pub unsafe fn cpu_scaling(num_cpus: i32) -> CPUInfoScaling {
    // We don't have a valid CPU count, so don't even bother.
    if num_cpus <= 0 {
        return CPUInfoScaling::UNKNOWN;
    }
    // On Linux, the CPUfreq subsystem exposes CPU information as files on the
    // local file system. If reading the exported files fails, then we may not be
    // running on Linux, so we silently ignore all the read errors.
    rt::scoped!(string, res = string::new());
    let mut cpu: i32 = 0;
    while cpu < num_cpus {
        {
            rt::object!(string, mut governor_file = str_cat_i8(Ptr::new(rt::literal(b"/sys/devices/system/cpu/cpu\0")), cpu.p(), Ptr::new(rt::literal(b"/cpufreq/scaling_governor\0"))));
            if read_from_file_string(governor_file.p(), res.p()) && !eq_str(res.p(), c"performance".p()) {
                return CPUInfoScaling::ENABLED;
            }
        }
        cpu = cpu.wrapping_add(1);
    }
    CPUInfoScaling::DISABLED
}

pub unsafe fn count_set_bits_in_cpu_map(val: Ptr<string>) -> i32 {
    let count_bits = |part: Ptr<string>| -> i32 {
        {
            rt::object!(string, t = add_str_copy(c"0x".p(), part));
            part.assign_move(t);
        }
        let mask = bitset::<64, __bitset_1<64>>::from_u64(stoul(part.raw(), ptr::null_mut(), 16) as u64);
        mask.count() as i32
    };
    let mut pos: usize = 0;
    let mut total: i32 = 0;
    while {
        pos = val.find_2(b',' as i8, 0);
        pos
    } != usize::MAX
    {
        {
            rt::object!(string, t = val.substr(0, pos));
            total = total.wrapping_add(count_bits(t));
        }
        rt::object!(string, t = val.substr(pos.wrapping_add(1), usize::MAX));
        val.assign_move(t);
    }
    if !val.empty() {
        total = total.wrapping_add(count_bits(Ptr::to(&mut rt::scoped(string::new_copy(val)).0)));
    }
    total
}

pub unsafe fn get_cache_sizes_from_kvfs(ret: Ptr<vector<CacheInfo, allocator<CacheInfo>>>) {
    *ret.m() = vector::new();
    let _res = rt::guard(ret);
    rt::scoped!(
        string,
        dir = string::with_value(c"/sys/devices/system/cpu/cpu0/cache/".p(), rt::zeroed!(allocator<i8>))
    );
    let mut idx: i32 = 0;
    loop {
        rt::scoped!(CacheInfo, info = CacheInfo::new());
        rt::object!(string, mut fpath = str_cat_i32(dir.p(), Ptr::new(rt::literal(b"index\0")), Ptr::to(&mut { idx }), Ptr::new(rt::literal(b"/\0"))));
        idx = idx.wrapping_add(1);
        rt::local!(f, ifstream);
        {
            rt::object!(string, t = str_cat::<5>(fpath.p(), Ptr::new(rt::literal(b"size\0"))));
            f.construct_with_value(t.c_str(), ios_base::IN);
        }
        let _f = rt::guard(f);
        if !f.is_open() {
            break;
        }
        rt::scoped!(string, suffix = string::new());
        f.cast::<istream>().shr_i32(info.size.p());
        if rt::virtual_base::<ifstream, ios>(f, -3).fail() {
            print_error_and_die::<28, 6>(
                Ptr::new(rt::literal(b"Failed while reading file '\0")),
                fpath.p(),
                Ptr::new(rt::literal(b"size'\0")),
            );
        }
        if rt::virtual_base::<ifstream, ios>(f, -3).good() {
            shr(f.cast(), suffix.p());
            if rt::virtual_base::<ifstream, ios>(f, -3).bad() {
                print_error_and_die_i8::<54>(Ptr::new(rt::literal(
                    b"Invalid cache size format: failed to read size suffix\0",
                )));
            } else if rt::virtual_base::<ifstream, ios>(f, -3).to_bool() && !eq_str(suffix.p(), c"K".p()) {
                print_error_and_die_2::<43, _, string>(
                    Ptr::new(rt::literal(b"Invalid cache size format: Expected bytes \0")),
                    suffix.p(),
                );
            } else if eq_str(suffix.p(), c"K".p()) {
                info.size = info.size.wrapping_mul(1024);
            }
        }
        if {
            rt::object!(string, t = str_cat::<5>(fpath.p(), Ptr::new(rt::literal(b"type\0"))));
            !read_from_file_string(t, info.type_.p())
        } {
            print_error_and_die::<26, 5>(
                Ptr::new(rt::literal(b"Failed to read from file \0")),
                fpath.p(),
                Ptr::new(rt::literal(b"type\0")),
            );
        }
        if {
            rt::object!(string, t = str_cat::<6>(fpath.p(), Ptr::new(rt::literal(b"level\0"))));
            !read_from_file_i32(t, info.level_.p())
        } {
            print_error_and_die::<26, 6>(
                Ptr::new(rt::literal(b"Failed to read from file \0")),
                fpath.p(),
                Ptr::new(rt::literal(b"level\0")),
            );
        }
        rt::scoped!(string, map_str = string::new());
        if {
            rt::object!(string, t = str_cat::<15>(fpath.p(), Ptr::new(rt::literal(b"shared_cpu_map\0"))));
            !read_from_file_string(t, map_str.p())
        } {
            print_error_and_die::<26, 15>(
                Ptr::new(rt::literal(b"Failed to read from file \0")),
                fpath.p(),
                Ptr::new(rt::literal(b"shared_cpu_map\0")),
            );
        }
        info.num_sharing = count_set_bits_in_cpu_map(Ptr::to(&mut rt::scoped(string::new_copy(map_str.p())).0));
        ret.push_back_copy_2(info.p());
    }
    core::mem::forget(_res);
}

pub unsafe fn get_cache_sizes(ret: Ptr<vector<CacheInfo, allocator<CacheInfo>>>) { get_cache_sizes_from_kvfs(ret); }

pub unsafe fn get_system_name(ret: Ptr<string>) {
    rt::local!(hostname, [i8; 64]);
    let ret_val = gethostname(hostname.raw() as *mut i8, 64);
    *ret.m() =
        if ret_val != 0 { string::new() } else { string::with_value(hostname.cast(), rt::zeroed!(allocator<i8>)) };
}

pub unsafe fn get_aslr() -> SystemInfoASLR {
    let curr_personality = personality(0xffffffff);
    if (curr_personality & ADDR_NO_RANDOMIZE as i32) != 0 { SystemInfoASLR::DISABLED } else { SystemInfoASLR::ENABLED }
}

pub unsafe fn get_num_cpus_impl() -> i32 {
    // Linux, Solaris, AIX, Haiku, WASM, etc.
    // Returns -1 in case of a failure.
    let num_cpu = sysconf(_SC_NPROCESSORS_ONLN as i32) as i32;
    if num_cpu < 0 {
        print_error_and_die_2::<50, _, _>(
            Ptr::new(rt::literal(b"sysconf(_SC_NPROCESSORS_ONLN) failed with error: \0")),
            Ptr::to(&mut Ptr::new(strerror(*__errno_location()))),
        );
    }
    num_cpu
}

pub unsafe fn get_num_cpus() -> i32 {
    let mut num_cpus = get_num_cpus_impl();
    if num_cpus < 1 {
        print_str(cerr.p(), c"Unable to extract number of CPUs.\n".p());
        // There must be at least one CPU on which we're running.
        num_cpus = 1;
    }
    num_cpus
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadAffinityGuard {
    pub reset_affinity: bool,
}

impl ThreadAffinityGuard {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { reset_affinity: false };
        this.reset_affinity = this.set_affinity();
        if !this.reset_affinity {
            print_str(
                cerr.p(),
                c"***WARNING*** Failed to set thread affinity. Estimated CPU frequency may be incorrect.\n".p(),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.reset_affinity {
            return;
        }
        print_error_and_die_i8::<32>(Ptr::new(rt::literal(b"Failed to reset thread affinity\0")))
    }

    #[inline]
    pub unsafe fn set_affinity(&self) -> bool { false }
}

impl rt::Destroy for ThreadAffinityGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadAffinityGuard) { ThreadAffinityGuard::destroy(&*this) }
}

pub unsafe fn get_cpu_cycles_per_second(scaling: CPUInfoScaling) -> f64 {
    // Currently, scaling is only used on linux path here,
    // suppress diagnostics about it being unused on other paths.
    let mut freq: isize = 0;
    // If the kernel is exporting the tsc frequency use that. There are issues
    // where cpuinfo_max_freq cannot be relied on because the BIOS may be
    // exporintg an invalid p-state (on x86) or p-states may be used to put the
    // processor in a new mode (turbo mode). Essentially, those frequencies
    // cannot always be relied upon. The same reasons apply to /proc/cpuinfo as
    // well.
    // If CPU scaling is disabled, use the *current* frequency.
    // Note that we specifically don't want to read cpuinfo_cur_freq,
    // because it is only readable by root.
    // Otherwise, if CPU scaling may be in effect, we want to use
    // the *maximum* frequency, not whatever CPU speed some random processor
    // happens to be using now.
    if {
        rt::scoped!(
            string,
            t = string::with_value(c"/sys/devices/system/cpu/cpu0/tsc_freq_khz".p(), rt::zeroed!(allocator<i8>))
        );
        rt::temp!(t_2, string);
        read_from_file_isize(t.p(), freq.p())
            || (matches!(scaling, CPUInfoScaling::DISABLED)
                && read_from_file_isize(
                    {
                        *t_2.p().m() = string::with_value(
                            c"/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq".p(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    freq.p(),
                ))
            || {
                rt::scoped!(
                    string,
                    t_3 = string::with_value(
                        c"/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq".p(),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                read_from_file_isize(t_3.p(), freq.p())
            }
    } {
        // The value is in kHz (as the file name suggests).  For example, on a
        // 2GHz warpstation, the file contains the value "2000000".
        return freq as f64 * 1000.0;
    }
    let error_value: f64 = -1.0;
    let mut bogo_clock = error_value;
    rt::object!(f = ifstream::construct_with_value(c"/proc/cpuinfo".p(), ios_base::IN));
    if !f.is_open() {
        print_str(cerr.p(), c"failed to open /proc/cpuinfo\n".p());
        return error_value;
    }
    let starts_with_key = |value: Ptr<string>, key: Ptr<string>| -> bool {
        if key.size() > value.size() {
            return false;
        }
        let cmp = |x: i8, y: i8| tolower(x as i32) == tolower(y as i32);
        equal(key.begin(), key.end(), value.begin(), cmp)
    };
    rt::scoped!(string, ln = string::new());
    while rt::virtual_base::<istream, ios>(getline(f.cast(), ln.p()), -3).to_bool() {
        if ln.empty() {
            continue;
        }
        let split_idx = ln.find_2(b':' as i8, 0);
        rt::scoped!(string, value_2 = string::new());
        if split_idx != usize::MAX {
            rt::object!(string, t = ln.substr(split_idx.wrapping_add(1), usize::MAX));
            value_2.assign_move(t);
        }
        // When parsing the "cpu MHz" and "bogomips" (fallback) entries, we only
        // accept positive values. Some environments (virtual machines) report zero,
        // which would cause infinite looping in WallTime_Init.
        if starts_with_key(
            ln.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"cpu MHz".p(), rt::zeroed!(allocator<i8>))).0),
        ) {
            if !value_2.empty() {
                let cycles_per_second = stod(value_2.p().raw(), ptr::null_mut()) * 1000000.0;
                if cycles_per_second > 0.0 {
                    return cycles_per_second;
                }
            }
        } else if starts_with_key(
            ln.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"bogomips".p(), rt::zeroed!(allocator<i8>))).0),
        ) {
            if !value_2.empty() {
                bogo_clock = stod(value_2.p().raw(), ptr::null_mut()) * 1000000.0;
                if bogo_clock < 0.0 {
                    bogo_clock = error_value;
                }
            }
        }
    }
    if rt::virtual_base::<ifstream, ios>(f, -3).bad() {
        print_str(cerr.p(), c"Failure reading /proc/cpuinfo\n".p());
        return error_value;
    }
    if !rt::virtual_base::<ifstream, ios>(f, -3).eof() {
        print_str(cerr.p(), c"Failed to read to end of /proc/cpuinfo\n".p());
        return error_value;
    }
    f.close();
    // If we found the bogomips clock, but nothing better, we'll use it (but
    // we're not happy about it); otherwise, fallback to the rough estimation
    // below.
    if bogo_clock >= 0.0 {
        return bogo_clock;
    }
    // If we've fallen through, attempt to roughly estimate the CPU clock rate.

    // Make sure to use the same cycle counter when starting and stopping the
    // cycle timer. We just pin the current thread to a cpu in the previous
    // affinity set.
    let _affinity_guard = rt::scoped(ThreadAffinityGuard::new());
    let start_time = chrono_clock_now();
    let start_ticks = now();
    // Impose load instead of calling sleep() to make sure the cycle counter
    // works.
    let rng = minstd_rand::new(start_ticks as usize);
    let mut state: usize = 0;
    loop {
        rng.discard(BATCH_SIZE as u64);
        let v = rng.call();
        state = state.wrapping_add(v);
        if !(chrono_clock_now() - start_time < ESTIMATE_TIME_S) {
            break;
        }
    }
    do_not_optimize(state.p());
    let end_ticks = now();
    let end_time = chrono_clock_now();
    end_ticks.wrapping_sub(start_ticks) as f64 / (end_time - start_time)
}

pub const ESTIMATE_TIME_S: f64 = 1.0;

pub const BATCH_SIZE: usize = 10000;

pub unsafe fn get_load_avg(ret: Ptr<vector<f64, allocator<f64>>>) {
    *ret.m() = vector::with_n_and_value_2(MAX_SAMPLES as usize, Ptr::to(&mut 0.0));
    let _res = rt::guard(ret);
    let nelem = getloadavg(ret.data_mut().raw(), MAX_SAMPLES);
    if nelem < 1 {
        ret.clear();
    } else {
        ret.resize(nelem as usize);
    }
    core::mem::forget(_res);
}

pub const MAX_SAMPLES: i32 = 3;

impl CPUInfo {
    pub unsafe fn get() -> Ptr<Self> {
        if GET_INFO_GUARD.begin() {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            p.construct();
            *GET_INFO.p().m() = p;
            GET_INFO_GUARD.end();
        }
        *GET_INFO.p()
    }
}

pub static GET_INFO: rt::Global<Ptr<CPUInfo>> = rt::Global::zeroed();

pub static GET_INFO_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CPUInfo {
    pub unsafe fn construct(&self) {
        self.m().num_cpus = get_num_cpus();
        self.m().scaling = cpu_scaling(self.num_cpus);
        self.m().cycles_per_second = get_cpu_cycles_per_second(self.scaling);
        get_cache_sizes(self.caches.p());
        get_load_avg(self.load_avg.p());
    }
}

impl SystemInfo {
    pub unsafe fn get() -> Ptr<Self> {
        if SYSTEM_INFO_GET_INFO_GUARD.begin() {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            p.construct();
            *SYSTEM_INFO_GET_INFO.p().m() = p;
            SYSTEM_INFO_GET_INFO_GUARD.end();
        }
        *SYSTEM_INFO_GET_INFO.p()
    }
}

pub static SYSTEM_INFO_GET_INFO: rt::Global<Ptr<SystemInfo>> = rt::Global::zeroed();

pub static SYSTEM_INFO_GET_INFO_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SystemInfo {
    pub unsafe fn construct(&self) {
        get_system_name(self.name.p());
        self.m().aslr_status = get_aslr();
    }
}
