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

use crate::copies::lib::istream::{getline, istream};
use crate::imports::{__errno_location, cerr, exit, gethostname, getloadavg, personality, strerror, sysconf};
use crate::lib::bitset::{__bitset_1, bitset};
use crate::lib::ctype::tolower;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::ostream::{flush, ostream, print_i8, print_str, print_string};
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

pub unsafe fn print_imp(out: *mut ostream) { print_i8(out, b'\n' as i8); }

pub unsafe fn print_imp_with_f_ostream_i8(out: *mut ostream, f: *mut i8) {
    print_str(out, f);
    print_imp(out);
}

pub unsafe fn print_imp_with_f<const N: usize>(out: *mut ostream, f: *const [i8; N]) {
    print_str(out, f as *const i8);
    print_imp(out);
}

pub unsafe fn print_imp_with_f_string_i8<const N: usize, const M: usize>(
    out: *mut ostream,
    f: *const [i8; N],
    rest: *mut string,
    rest_2: *const [i8; M],
) {
    print_str(out, f as *const i8);
    print_imp_with_f_i8_array::<M>(out, rest, rest_2);
}

pub unsafe fn print_imp_with_f_string_ostream(out: *mut ostream, f: *const [i8; 43], rest: *mut string) {
    print_str(out, f as *const i8);
    print_imp_with_f_ostream_string(out, rest);
}

pub unsafe fn print_imp_with_f_i8_ptr(out: *mut ostream, f: *const [i8; 50], rest: *mut *mut i8) {
    print_str(out, f as *const i8);
    print_imp_with_f_ostream_i8(out, *rest);
}

pub unsafe fn print_imp_with_f_i8_array<const N: usize>(out: *mut ostream, f: *mut string, rest: *const [i8; N]) {
    print_string(out, f);
    print_imp_with_f::<N>(out, rest);
}

pub unsafe fn print_imp_with_f_ostream_string(out: *mut ostream, f: *mut string) {
    print_string(out, f);
    print_imp(out);
}

rt::forward!(*mut ostream as PrintImp<43, string, *const [i8; 43], *mut string>: print_imp(out: Self, f: *const [i8; 43], rest: *mut string) = print_imp_with_f_string_ostream);
rt::forward!(*mut ostream as PrintImp<50, *mut i8, *const [i8; 50], *mut i8>: print_imp(out: Self, f: *const [i8; 50], rest: *mut *mut i8) = print_imp_with_f_i8_ptr);

pub trait PrintImp<const N: usize, T, First, Rest0>: Sized {
    unsafe fn print_imp(out: *mut ostream, f: First, rest: *mut T);
}

pub unsafe fn print_error_and_die<const N: usize, const M: usize>(
    args: *const [i8; N],
    args_2: *mut string,
    args_3: *const [i8; M],
) -> ! {
    print_imp_with_f_string_i8::<N, M>(cerr.p(), args, args_2, args_3);
    ostream::shl(cerr.p(), Some(flush));
    exit(1)
}

pub unsafe fn print_error_and_die_i8<const N: usize>(args: *const [i8; N]) -> ! {
    print_imp_with_f::<N>(cerr.p(), args);
    ostream::shl(cerr.p(), Some(flush));
    exit(1)
}

pub unsafe fn print_error_and_die_2<const N: usize, T: Copy, U: Copy>(args: *const [i8; N], args_2: *mut T) -> !
where
    *mut ostream: PrintImp<N, T, *const [i8; N], *mut U>,
{
    <*mut ostream as PrintImp<N, T, *const [i8; N], *mut U>>::print_imp(cerr.p(), args, args_2);
    ostream::shl(cerr.p(), Some(flush));
    exit(1)
}

pub unsafe fn read_from_file_i32(fname: *const string, arg: *mut i32) -> bool {
    *arg = 0;
    rt::object!(f = ifstream::construct_with_s(string::c_str(fname), ios_base::IN));
    if !ifstream::is_open(f) {
        return false;
    }
    istream::shr_i32(f as *mut istream, arg);
    ios::good(rt::virtual_base_const::<ifstream, ios>(f, -3))
}

pub unsafe fn read_from_file_isize(fname: *const string, arg: *mut isize) -> bool {
    *arg = 0;
    rt::object!(f = ifstream::construct_with_s(string::c_str(fname), ios_base::IN));
    if !ifstream::is_open(f) {
        return false;
    }
    istream::shr(f as *mut istream, arg);
    ios::good(rt::virtual_base_const::<ifstream, ios>(f, -3))
}

pub unsafe fn read_from_file_string(fname: *const string, arg: *mut string) -> bool {
    string::assign_move(arg, &mut rt::scoped(string::new()).0);
    rt::object!(f = ifstream::construct_with_s(string::c_str(fname), ios_base::IN));
    if !ifstream::is_open(f) {
        return false;
    }
    shr(f as *mut istream, arg);
    ios::good(rt::virtual_base_const::<ifstream, ios>(f, -3))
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
            let mut governor_file = rt::room!(string);
            str_cat_i8(
                &raw mut governor_file,
                rt::literal(b"/sys/devices/system/cpu/cpu\0"),
                &raw mut cpu,
                rt::literal(b"/cpufreq/scaling_governor\0"),
            );
            let _governor_file = rt::guard(&raw mut governor_file);
            if read_from_file_string(&raw const governor_file, &raw mut res)
                && !eq_str(&raw const res, c"performance".as_ptr())
            {
                return CPUInfoScaling::ENABLED;
            }
        }
        cpu = cpu.wrapping_add(1);
    }
    CPUInfoScaling::DISABLED
}

pub unsafe fn count_set_bits_in_cpu_map(val: *mut string) -> i32 {
    let count_bits = |part: *mut string| -> i32 {
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), c"0x".as_ptr(), part);
            string::assign_move(part, t.live());
        }
        let mask = bitset::<64, __bitset_1<64>>::from_u64(stoul(part, std::ptr::null_mut::<usize>(), 16) as u64);
        mask.count() as i32
    };
    let mut pos: usize = 0;
    let mut total: i32 = 0;
    while {
        pos = string::find_2(val, b',' as i8, 0);
        pos
    } != usize::MAX
    {
        {
            rt::temp!(t, string);
            total = total.wrapping_add(count_bits({
                string::substr(t.p(), val, 0, pos);
                t.live()
            }));
        }
        {
            rt::temp!(t, string);
            string::substr(t.p(), val, pos.wrapping_add(1), usize::MAX);
            string::assign_move(val, t.live());
        }
    }
    if !string::empty(val) {
        total = total.wrapping_add(count_bits(&mut rt::scoped(string::new_copy(val)).0));
    }
    total
}

pub unsafe fn get_cache_sizes_from_kvfs(ret: *mut vector<CacheInfo, allocator<CacheInfo>>) {
    *ret = vector::<CacheInfo, allocator<CacheInfo>>::new();
    let _res = rt::guard(ret);
    rt::scoped!(
        string,
        dir = string::with_s(c"/sys/devices/system/cpu/cpu0/cache/".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    let mut idx: i32 = 0;
    loop {
        rt::scoped!(CacheInfo, info = CacheInfo::new());
        let mut fpath = rt::room!(string);
        str_cat_i32(&raw mut fpath, &raw mut dir, rt::literal(b"index\0"), &mut { idx }, rt::literal(b"/\0"));
        let _fpath = rt::guard(&raw mut fpath);
        idx = idx.wrapping_add(1);
        rt::local!(f, ifstream);
        {
            rt::temp!(t, string);
            str_cat::<5>(t.p(), &raw mut fpath, rt::literal(b"size\0"));
            ifstream::construct_with_s(f, string::c_str(t.live()), ios_base::IN);
        }
        let _f = rt::guard(f);
        if !ifstream::is_open(f) {
            break;
        }
        rt::scoped!(string, suffix = string::new());
        istream::shr_i32(f as *mut istream, &raw mut info.size);
        if ios::fail(rt::virtual_base_const::<ifstream, ios>(f, -3)) {
            print_error_and_die::<28, 6>(
                rt::literal(b"Failed while reading file '\0"),
                &raw mut fpath,
                rt::literal(b"size'\0"),
            );
        }
        if ios::good(rt::virtual_base_const::<ifstream, ios>(f, -3)) {
            shr(f as *mut istream, &raw mut suffix);
            if ios::bad(rt::virtual_base_const::<ifstream, ios>(f, -3)) {
                print_error_and_die_i8::<54>(rt::literal(b"Invalid cache size format: failed to read size suffix\0"));
            } else if ios::to_bool(rt::virtual_base_const::<ifstream, ios>(f, -3))
                && !eq_str(&raw const suffix, c"K".as_ptr())
            {
                print_error_and_die_2::<43, string, string>(
                    rt::literal(b"Invalid cache size format: Expected bytes \0"),
                    &raw mut suffix,
                );
            } else if eq_str(&raw const suffix, c"K".as_ptr()) {
                info.size = info.size.wrapping_mul(1024);
            }
        }
        if {
            rt::temp!(t, string);
            str_cat::<5>(t.p(), &raw mut fpath, rt::literal(b"type\0"));
            !read_from_file_string(t.live(), &raw mut info.type_)
        } {
            print_error_and_die::<26, 5>(
                rt::literal(b"Failed to read from file \0"),
                &raw mut fpath,
                rt::literal(b"type\0"),
            );
        }
        if {
            rt::temp!(t, string);
            str_cat::<6>(t.p(), &raw mut fpath, rt::literal(b"level\0"));
            !read_from_file_i32(t.live(), &raw mut info.level_)
        } {
            print_error_and_die::<26, 6>(
                rt::literal(b"Failed to read from file \0"),
                &raw mut fpath,
                rt::literal(b"level\0"),
            );
        }
        rt::scoped!(string, map_str = string::new());
        if {
            rt::temp!(t, string);
            str_cat::<15>(t.p(), &raw mut fpath, rt::literal(b"shared_cpu_map\0"));
            !read_from_file_string(t.live(), &raw mut map_str)
        } {
            print_error_and_die::<26, 15>(
                rt::literal(b"Failed to read from file \0"),
                &raw mut fpath,
                rt::literal(b"shared_cpu_map\0"),
            );
        }
        info.num_sharing = count_set_bits_in_cpu_map(&mut rt::scoped(string::new_copy(&raw const map_str)).0);
        vector::<CacheInfo, allocator<CacheInfo>>::push_back_copy_3(ret, &raw const info);
    }
    core::mem::forget(_res);
}

pub unsafe fn get_cache_sizes(ret: *mut vector<CacheInfo, allocator<CacheInfo>>) { get_cache_sizes_from_kvfs(ret); }

pub unsafe fn get_system_name(ret: *mut string) {
    rt::local!(hostname, [i8; 64]);
    let ret_val = gethostname(hostname as *mut i8, 64);
    *ret = if ret_val != 0 { string::new() } else { string::with_s(hostname as *const i8, rt::zeroed!(allocator<i8>)) };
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
        print_error_and_die_2::<50, *mut i8, i8>(
            rt::literal(b"sysconf(_SC_NPROCESSORS_ONLN) failed with error: \0"),
            &mut strerror(*__errno_location()),
        );
    }
    num_cpu
}

pub unsafe fn get_num_cpus() -> i32 {
    let mut num_cpus = get_num_cpus_impl();
    if num_cpus < 1 {
        print_str(cerr.p(), c"Unable to extract number of CPUs.\n".as_ptr());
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
        this.reset_affinity = Self::set_affinity(&raw mut this);
        if !this.reset_affinity {
            print_str(
                cerr.p(),
                c"***WARNING*** Failed to set thread affinity. Estimated CPU frequency may be incorrect.\n".as_ptr(),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).reset_affinity {
            return;
        }
        print_error_and_die_i8::<32>(rt::literal(b"Failed to reset thread affinity\0"))
    }

    #[inline]
    pub unsafe fn set_affinity(this: *mut Self) -> bool { false }
}

impl rt::Destroy for ThreadAffinityGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadAffinityGuard) { ThreadAffinityGuard::destroy(this) }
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        *t.p() = string::with_s(c"/sys/devices/system/cpu/cpu0/tsc_freq_khz".as_ptr(), rt::zeroed!(allocator<i8>));
        read_from_file_isize(t.live(), &raw mut freq)
            || (matches!(scaling, CPUInfoScaling::DISABLED)
                && read_from_file_isize(
                    {
                        *t_2.p() = string::with_s(
                            c"/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    &raw mut freq,
                ))
            || read_from_file_isize(
                {
                    *t_3.p() = string::with_s(
                        c"/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
                &raw mut freq,
            )
    } {
        // The value is in kHz (as the file name suggests).  For example, on a
        // 2GHz warpstation, the file contains the value "2000000".
        return freq as f64 * 1000.0;
    }
    let error_value: f64 = -1.0;
    let mut bogo_clock = error_value;
    rt::object!(f = ifstream::construct_with_s(c"/proc/cpuinfo".as_ptr(), ios_base::IN));
    if !ifstream::is_open(f) {
        print_str(cerr.p(), c"failed to open /proc/cpuinfo\n".as_ptr());
        return error_value;
    }
    let starts_with_key = |value: *const string, key: *const string| -> bool {
        if string::size(key) > string::size(value) {
            return false;
        }
        let cmp = |x: i8, y: i8| tolower(x as i32) == tolower(y as i32);
        equal(string::begin(key), string::end(key), string::begin(value), cmp)
    };
    rt::scoped!(string, ln = string::new());
    while ios::to_bool(rt::virtual_base_const::<istream, ios>(getline(f as *mut istream, &raw mut ln), -3)) {
        if string::empty(&raw const ln) {
            continue;
        }
        let split_idx = string::find_2(&raw const ln, b':' as i8, 0);
        rt::scoped!(string, value_2 = string::new());
        if split_idx != usize::MAX {
            {
                rt::temp!(t, string);
                string::substr(t.p(), &raw const ln, split_idx + 1, usize::MAX);
                string::assign_move(&raw mut value_2, t.live());
            }
        }
        // When parsing the "cpu MHz" and "bogomips" (fallback) entries, we only
        // accept positive values. Some environments (virtual machines) report zero,
        // which would cause infinite looping in WallTime_Init.
        if starts_with_key(
            &raw const ln,
            &rt::scoped(string::with_s(c"cpu MHz".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) {
            if !string::empty(&raw const value_2) {
                let cycles_per_second = stod(&raw const value_2, std::ptr::null_mut::<usize>()) * 1000000.0;
                if cycles_per_second > 0.0 {
                    return cycles_per_second;
                }
            }
        } else if starts_with_key(
            &raw const ln,
            &rt::scoped(string::with_s(c"bogomips".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) {
            if !string::empty(&raw const value_2) {
                bogo_clock = stod(&raw const value_2, std::ptr::null_mut::<usize>()) * 1000000.0;
                if bogo_clock < 0.0 {
                    bogo_clock = error_value;
                }
            }
        }
    }
    if ios::bad(rt::virtual_base_const::<ifstream, ios>(f, -3)) {
        print_str(cerr.p(), c"Failure reading /proc/cpuinfo\n".as_ptr());
        return error_value;
    }
    if !ios::eof(rt::virtual_base_const::<ifstream, ios>(f, -3)) {
        print_str(cerr.p(), c"Failed to read to end of /proc/cpuinfo\n".as_ptr());
        return error_value;
    }
    ifstream::close(f);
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
    let mut rng = minstd_rand::new(start_ticks as usize);
    let mut state: usize = 0;
    loop {
        minstd_rand::discard(&raw mut rng, BATCH_SIZE as u64);
        let v = minstd_rand::call(&raw mut rng);
        state = state.wrapping_add(v);
        if !(chrono_clock_now() - start_time < ESTIMATE_TIME_S) {
            break;
        }
    }
    do_not_optimize::<usize>(&raw mut state);
    let end_ticks = now();
    let end_time = chrono_clock_now();
    end_ticks.wrapping_sub(start_ticks) as f64 / (end_time - start_time)
}

pub const ESTIMATE_TIME_S: f64 = 1.0;

pub const BATCH_SIZE: usize = 10000;

pub unsafe fn get_load_avg(ret: *mut vector<f64, allocator<f64>>) {
    *ret = vector::<f64, allocator<f64>>::with_n_and_x(MAX_SAMPLES as usize, &0.0);
    let _res = rt::guard(ret);
    let nelem = getloadavg(vector::<f64, allocator<f64>>::data_mut(ret), MAX_SAMPLES);
    if nelem < 1 {
        vector::<f64, allocator<f64>>::clear(ret);
    } else {
        vector::<f64, allocator<f64>>::resize(ret, nelem as usize);
    }
    core::mem::forget(_res);
}

pub const MAX_SAMPLES: i32 = 3;

impl CPUInfo {
    pub unsafe fn get() -> *const Self {
        if GET_INFO_GUARD.begin() {
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(p);
            *GET_INFO.p() = p;
            GET_INFO_GUARD.end();
        }
        *GET_INFO.p()
    }
}

pub static GET_INFO: rt::Global<*const CPUInfo> = rt::Global::zeroed();

pub static GET_INFO_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CPUInfo {
    pub unsafe fn construct(this: *mut Self) {
        (*this).num_cpus = get_num_cpus();
        (*this).scaling = cpu_scaling((*this).num_cpus);
        (*this).cycles_per_second = get_cpu_cycles_per_second((*this).scaling);
        get_cache_sizes(&raw mut (*this).caches);
        get_load_avg(&raw mut (*this).load_avg);
    }
}

impl SystemInfo {
    pub unsafe fn get() -> *const Self {
        if SYSTEM_INFO_GET_INFO_GUARD.begin() {
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(p);
            *SYSTEM_INFO_GET_INFO.p() = p;
            SYSTEM_INFO_GET_INFO_GUARD.end();
        }
        *SYSTEM_INFO_GET_INFO.p()
    }
}

pub static SYSTEM_INFO_GET_INFO: rt::Global<*const SystemInfo> = rt::Global::zeroed();

pub static SYSTEM_INFO_GET_INFO_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SystemInfo {
    pub unsafe fn construct(this: *mut Self) {
        get_system_name(&raw mut (*this).name);
        (*this).aslr_status = get_aslr();
    }
}
