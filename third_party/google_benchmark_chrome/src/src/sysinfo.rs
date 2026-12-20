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

use crate::copies::lib::istream::{basic_istream, getline};
use crate::experimental::redline::core_::tunable::Call;
use crate::imports::{__errno_location, cerr, exit, gethostname, getloadavg, personality, strerror, sysconf};
use crate::lib::bitset::Bitset64;
use crate::lib::ctype::tolower;
use crate::lib::fstream::basic_ifstream;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, flush, print_i8, print_str, print_string};
use crate::lib::string::{add_str, basic_string, eq_str};
use crate::lib::vector::{VectorCacheInfo, VectorF64Allocator};
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_NPROCESSORS_ONLN;
use crate::lib::x86_64_linux_gnu::sys::personality::ADDR_NO_RANDOMIZE;
use crate::src::copies::lib::istream::shr;
use crate::test_::benchmarks::cpp::copies::lib::algorithm::equal;
use crate::test_::benchmarks::cpp::copies::lib::random::linear_congruential_engine;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{
    CPUInfo, CPUInfoScaling, CacheInfo, SystemInfo, SystemInfoASLR,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::do_not_optimize;
use crate::third_party::google_benchmark_chrome::src::src::cycleclock::now;
use crate::third_party::google_benchmark_chrome::src::src::string_util::{str_cat, str_cat_i32, str_cat_i8};
use crate::third_party::google_benchmark_chrome::src::src::timers::chrono_clock_now;
use crate::third_party::libc__::src::src::string::{stod, stoul};

pub unsafe fn print_imp(out: *mut basic_ostream) { print_i8(out, b'\n' as i8); }

pub unsafe fn print_imp_with_f_ostream_i8(out: *mut basic_ostream, f: *mut i8) {
    print_str(out, f);
    print_imp(out);
}

pub unsafe fn print_imp_with_f<const N: usize>(out: *mut basic_ostream, f: *const [i8; N]) {
    print_str(out, f as *const i8);
    print_imp(out);
}

pub unsafe fn print_imp_with_f_string_i8<const N: usize, const M: usize>(
    out: *mut basic_ostream,
    f: *const [i8; N],
    rest: *mut basic_string<i8>,
    rest_4: *const [i8; M],
) {
    print_str(out, f as *const i8);
    print_imp_with_f_i8_array::<M>(out, rest, rest_4);
}

pub trait PrintImp<const N: usize, T, First, Rest0>: Sized {
    unsafe fn print_imp(out: *mut basic_ostream, f: First, rest: *mut T);
}

pub unsafe fn print_imp_with_f_string_ostream(
    out: *mut basic_ostream,
    f: *const [i8; 43],
    rest: *mut basic_string<i8>,
) {
    print_str(out, f as *const i8);
    print_imp_with_f_ostream_string(out, rest);
}

pub unsafe fn print_imp_with_f_i8_ptr(out: *mut basic_ostream, f: *const [i8; 50], rest: *mut *mut i8) {
    print_str(out, f as *const i8);
    print_imp_with_f_ostream_i8(out, *rest);
}

pub unsafe fn print_imp_with_f_i8_array<const N: usize>(
    out: *mut basic_ostream,
    f: *mut basic_string<i8>,
    rest: *const [i8; N],
) {
    print_string(out, f);
    print_imp_with_f::<N>(out, rest);
}

pub unsafe fn print_imp_with_f_ostream_string(out: *mut basic_ostream, f: *mut basic_string<i8>) {
    print_string(out, f);
    print_imp(out);
}

impl PrintImp<43, basic_string<i8>, *const [i8; 43], *mut basic_string<i8>> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_imp(out: Self, f: *const [i8; 43], rest: *mut basic_string<i8>) {
        print_imp_with_f_string_ostream(out, f, rest)
    }
}

impl PrintImp<50, *mut i8, *const [i8; 50], *mut i8> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_imp(out: Self, f: *const [i8; 50], rest: *mut *mut i8) { print_imp_with_f_i8_ptr(out, f, rest) }
}

pub unsafe fn print_error_and_die<const N: usize, const M: usize>(
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
) -> ! {
    print_imp_with_f_string_i8::<N, M>(cerr.p(), args, args_2, args_3);
    basic_ostream::shl(cerr.p(), Some(flush));
    exit(1)
}

pub unsafe fn print_error_and_die_i8<const N: usize>(args: *const [i8; N]) -> ! {
    print_imp_with_f::<N>(cerr.p(), args);
    basic_ostream::shl(cerr.p(), Some(flush));
    exit(1)
}

pub unsafe fn print_error_and_die_2<const N: usize, T: Copy, U: Copy>(args: *const [i8; N], args_2: *mut T) -> !
where
    *mut basic_ostream: PrintImp<N, T, *const [i8; N], *mut U>,
{
    <*mut basic_ostream as PrintImp<N, T, *const [i8; N], *mut U>>::print_imp(cerr.p(), args, args_2);
    basic_ostream::shl(cerr.p(), Some(flush));
    exit(1)
}

pub unsafe fn read_from_file_i32(fname: *const basic_string<i8>, arg: *mut i32) -> bool {
    *arg = 0;
    rt::object!(f = basic_ifstream::construct_with_s(<basic_string<i8>>::c_str(fname), ios_base::IN));
    if !basic_ifstream::is_open(f) {
        return false;
    }
    basic_istream::shr_i32(f as *mut basic_istream, arg);
    basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(f, -3))
}

pub unsafe fn read_from_file_isize(fname: *const basic_string<i8>, arg: *mut isize) -> bool {
    *arg = 0;
    rt::object!(f = basic_ifstream::construct_with_s(<basic_string<i8>>::c_str(fname), ios_base::IN));
    if !basic_ifstream::is_open(f) {
        return false;
    }
    basic_istream::shr(f as *mut basic_istream, arg);
    basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(f, -3))
}

pub unsafe fn read_from_file_string(fname: *const basic_string<i8>, arg: *mut basic_string<i8>) -> bool {
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct(t.p());
        <basic_string<i8>>::assign_move(arg, t.live());
    }
    rt::object!(f = basic_ifstream::construct_with_s(<basic_string<i8>>::c_str(fname), ios_base::IN));
    if !basic_ifstream::is_open(f) {
        return false;
    }
    shr(f as *mut basic_istream, arg);
    basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(f, -3))
}

pub unsafe fn cpu_scaling(num_cpus: i32) -> CPUInfoScaling {
    // We don't have a valid CPU count, so don't even bother.
    if num_cpus <= 0 {
        return CPUInfoScaling::UNKNOWN;
    }
    // On Linux, the CPUfreq subsystem exposes CPU information as files on the
    // local file system. If reading the exported files fails, then we may not be
    // running on Linux, so we silently ignore all the read errors.
    rt::object!(basic_string<i8>, res = <basic_string<i8>>::construct());
    let mut cpu: i32 = 0;
    while cpu < num_cpus {
        {
            let mut governor_file = rt::room!(basic_string<i8>);
            str_cat_i8(
                &raw mut governor_file,
                rt::literal(b"/sys/devices/system/cpu/cpu\0"),
                &raw mut cpu,
                rt::literal(b"/cpufreq/scaling_governor\0"),
            );
            let _governor_file = rt::guard(&raw mut governor_file);
            if read_from_file_string(&raw const governor_file, res) && !eq_str(res, c"performance".as_ptr()) {
                return CPUInfoScaling::ENABLED;
            }
        }
        cpu = cpu.wrapping_add(1);
    }
    CPUInfoScaling::DISABLED
}

pub unsafe fn count_set_bits_in_cpu_map(val: *mut basic_string<i8>) -> i32 {
    let count_bits = CountSetBitsInCPUMapClosure { _empty: 0 };
    let mut pos: usize = 0;
    let mut total: i32 = 0;
    while {
        pos = <basic_string<i8>>::find_2(val, b',' as i8, 0);
        pos
    } != usize::MAX
    {
        {
            rt::temp!(t, basic_string<i8>);
            total = total.wrapping_add(CountSetBitsInCPUMapClosure::call(&raw const count_bits, {
                <basic_string<i8>>::substr(t.p(), val, 0, pos);
                t.live()
            }));
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::substr(t.p(), val, pos.wrapping_add(1), usize::MAX);
            <basic_string<i8>>::assign_move(val, t.live());
        }
    }
    if !<basic_string<i8>>::empty(val) {
        {
            rt::temp!(t, basic_string<i8>);
            total = total.wrapping_add(CountSetBitsInCPUMapClosure::call(&raw const count_bits, {
                <basic_string<i8>>::construct_copy(t.p(), val);
                t.live()
            }));
        }
    }
    total
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountSetBitsInCPUMapClosure {
    pub _empty: u8,
}

impl CountSetBitsInCPUMapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, part: *mut basic_string<i8>) -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"0x".as_ptr(), part);
            <basic_string<i8>>::assign_move(part, t.live());
        }
        let mask = Bitset64::from_u64(stoul(part, std::ptr::null_mut::<usize>(), 16) as u64);
        mask.count() as i32
    }
}

pub unsafe fn get_cache_sizes_from_kvfs(ret: *mut VectorCacheInfo) {
    *ret = VectorCacheInfo::new();
    let _res = rt::guard(ret);
    rt::object!(
        basic_string<i8>,
        dir = <basic_string<i8>>::construct_with_s(
            c"/sys/devices/system/cpu/cpu0/cache/".as_ptr(),
            rt::zeroed!(allocator<i8>)
        )
    );
    let mut idx: i32 = 0;
    loop {
        rt::object!(info = CacheInfo::construct());
        let mut fpath = rt::room!(basic_string<i8>);
        str_cat_i32(&raw mut fpath, dir, rt::literal(b"index\0"), &mut { idx }, rt::literal(b"/\0"));
        let _fpath = rt::guard(&raw mut fpath);
        idx = idx.wrapping_add(1);
        rt::local!(f, basic_ifstream);
        {
            rt::temp!(t, basic_string<i8>);
            str_cat::<5>(t.p(), &raw mut fpath, rt::literal(b"size\0"));
            basic_ifstream::construct_with_s(f, <basic_string<i8>>::c_str(t.live()), ios_base::IN);
        }
        let _f = rt::guard(f);
        if !basic_ifstream::is_open(f) {
            break;
        }
        rt::object!(basic_string<i8>, suffix = <basic_string<i8>>::construct());
        basic_istream::shr_i32(f as *mut basic_istream, &raw mut (*info).size);
        if basic_ios::fail(rt::virtual_base_const::<basic_ifstream, basic_ios>(f, -3)) {
            print_error_and_die::<28, 6>(
                rt::literal(b"Failed while reading file '\0"),
                &raw mut fpath,
                rt::literal(b"size'\0"),
            );
        }
        if basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(f, -3)) {
            shr(f as *mut basic_istream, suffix);
            if basic_ios::bad(rt::virtual_base_const::<basic_ifstream, basic_ios>(f, -3)) {
                print_error_and_die_i8::<54>(rt::literal(b"Invalid cache size format: failed to read size suffix\0"));
            } else if basic_ios::to_bool(rt::virtual_base_const::<basic_ifstream, basic_ios>(f, -3))
                && !eq_str(suffix, c"K".as_ptr())
            {
                print_error_and_die_2::<43, basic_string<i8>, basic_string<i8>>(
                    rt::literal(b"Invalid cache size format: Expected bytes \0"),
                    suffix,
                );
            } else if eq_str(suffix, c"K".as_ptr()) {
                (*info).size = (*info).size.wrapping_mul(1024);
            }
        }
        if {
            rt::temp!(t, basic_string<i8>);
            str_cat::<5>(t.p(), &raw mut fpath, rt::literal(b"type\0"));
            !read_from_file_string(t.live(), &raw mut (*info).type_)
        } {
            print_error_and_die::<26, 5>(
                rt::literal(b"Failed to read from file \0"),
                &raw mut fpath,
                rt::literal(b"type\0"),
            );
        }
        if {
            rt::temp!(t, basic_string<i8>);
            str_cat::<6>(t.p(), &raw mut fpath, rt::literal(b"level\0"));
            !read_from_file_i32(t.live(), &raw mut (*info).level_)
        } {
            print_error_and_die::<26, 6>(
                rt::literal(b"Failed to read from file \0"),
                &raw mut fpath,
                rt::literal(b"level\0"),
            );
        }
        rt::object!(basic_string<i8>, map_str = <basic_string<i8>>::construct());
        if {
            rt::temp!(t, basic_string<i8>);
            str_cat::<15>(t.p(), &raw mut fpath, rt::literal(b"shared_cpu_map\0"));
            !read_from_file_string(t.live(), map_str)
        } {
            print_error_and_die::<26, 15>(
                rt::literal(b"Failed to read from file \0"),
                &raw mut fpath,
                rt::literal(b"shared_cpu_map\0"),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_copy(t.p(), map_str);
            (*info).num_sharing = count_set_bits_in_cpu_map(t.live());
        }
        VectorCacheInfo::push_back_2(ret, info);
    }
    core::mem::forget(_res);
}

pub unsafe fn get_cache_sizes(ret: *mut VectorCacheInfo) { get_cache_sizes_from_kvfs(ret); }

pub unsafe fn get_system_name(ret: *mut basic_string<i8>) {
    rt::local!(hostname, [i8; 64]);
    let ret_val = gethostname(hostname as *mut i8, 64);
    if ret_val != 0 {
        <basic_string<i8>>::construct(ret);
    } else {
        <basic_string<i8>>::construct_with_s(ret, hostname as *const i8, rt::zeroed!(allocator<i8>));
    }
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"/sys/devices/system/cpu/cpu0/tsc_freq_khz".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        read_from_file_isize(t.live(), &raw mut freq)
            || (matches!(scaling, CPUInfoScaling::DISABLED)
                && read_from_file_isize(
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    &raw mut freq,
                ))
            || read_from_file_isize(
                {
                    <basic_string<i8>>::construct_with_s(
                        t_3.p(),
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
    rt::object!(f = basic_ifstream::construct_with_s(c"/proc/cpuinfo".as_ptr(), ios_base::IN));
    if !basic_ifstream::is_open(f) {
        print_str(cerr.p(), c"failed to open /proc/cpuinfo\n".as_ptr());
        return error_value;
    }
    let starts_with_key = GetCPUCyclesPerSecondClosure_2 { _empty: 0 };
    rt::object!(basic_string<i8>, ln = <basic_string<i8>>::construct());
    while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
        getline(f as *mut basic_istream, ln),
        -3,
    )) {
        if <basic_string<i8>>::empty(ln) {
            continue;
        }
        let split_idx = <basic_string<i8>>::find_2(ln, b':' as i8, 0);
        rt::object!(basic_string<i8>, value = <basic_string<i8>>::construct());
        if split_idx != usize::MAX {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), ln, split_idx + 1, usize::MAX);
                <basic_string<i8>>::assign_move(value, t.live());
            }
        }
        // When parsing the "cpu MHz" and "bogomips" (fallback) entries, we only
        // accept positive values. Some environments (virtual machines) report zero,
        // which would cause infinite looping in WallTime_Init.
        if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"cpu MHz".as_ptr(), rt::zeroed!(allocator<i8>));
            GetCPUCyclesPerSecondClosure_2::call(&raw const starts_with_key, ln, t.live())
        } {
            if !<basic_string<i8>>::empty(value) {
                let cycles_per_second = stod(value, std::ptr::null_mut::<usize>()) * 1000000.0;
                if cycles_per_second > 0.0 {
                    return cycles_per_second;
                }
            }
        } else if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"bogomips".as_ptr(), rt::zeroed!(allocator<i8>));
            GetCPUCyclesPerSecondClosure_2::call(&raw const starts_with_key, ln, t.live())
        } {
            if !<basic_string<i8>>::empty(value) {
                bogo_clock = stod(value, std::ptr::null_mut::<usize>()) * 1000000.0;
                if bogo_clock < 0.0 {
                    bogo_clock = error_value;
                }
            }
        }
    }
    if basic_ios::bad(rt::virtual_base_const::<basic_ifstream, basic_ios>(f, -3)) {
        print_str(cerr.p(), c"Failure reading /proc/cpuinfo\n".as_ptr());
        return error_value;
    }
    if !basic_ios::eof(rt::virtual_base_const::<basic_ifstream, basic_ios>(f, -3)) {
        print_str(cerr.p(), c"Failed to read to end of /proc/cpuinfo\n".as_ptr());
        return error_value;
    }
    basic_ifstream::close(f);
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
    let mut rng = linear_congruential_engine::new(start_ticks as usize);
    let mut state: usize = 0;
    loop {
        linear_congruential_engine::discard(&raw mut rng, BATCH_SIZE as u64);
        let v = linear_congruential_engine::call(&raw mut rng);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetCPUCyclesPerSecondClosure_2 {
    pub _empty: u8,
}

impl GetCPUCyclesPerSecondClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *const basic_string<i8>, key: *const basic_string<i8>) -> bool {
        if <basic_string<i8>>::size(key) > <basic_string<i8>>::size(value) {
            return false;
        }
        let cmp = GetCPUCyclesPerSecondClosure { _empty: 0 };
        equal(
            <basic_string<i8>>::begin_const(key),
            <basic_string<i8>>::end_const(key),
            <basic_string<i8>>::begin_const(value),
            cmp,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetCPUCyclesPerSecondClosure {
    pub _empty: u8,
}

impl GetCPUCyclesPerSecondClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, x: i8, y: i8) -> bool { tolower(x as i32) == tolower(y as i32) }
}

pub const ESTIMATE_TIME_S: f64 = 1.0;

pub const BATCH_SIZE: usize = 10000;

impl Call<i8, i8, bool> for GetCPUCyclesPerSecondClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, x: i8, y: i8) -> bool { GetCPUCyclesPerSecondClosure::call(this, x, y) }
}

pub unsafe fn get_load_avg(ret: *mut VectorF64Allocator) {
    VectorF64Allocator::construct_with_x(ret, MAX_SAMPLES as usize, &0.0);
    let _res = rt::guard(ret);
    let nelem = getloadavg(VectorF64Allocator::data(ret), MAX_SAMPLES);
    if nelem < 1 {
        VectorF64Allocator::clear(ret);
    } else {
        VectorF64Allocator::resize(ret, nelem as usize);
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
