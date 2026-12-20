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

use crate::imports::{__errno_location, cerr, exit, gethostname, getloadavg, personality, strerror, sysconf};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{
    flush_i8_char_traits_i8, op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr,
    op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__random::linear_congruential_engine::minstd_rand;
use crate::lib::bitset::bitset_64;
use crate::lib::ctype::tolower;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, istream};
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_NPROCESSORS_ONLN;
use crate::lib::x86_64_linux_gnu::sys::personality::ADDR_NO_RANDOMIZE;
use crate::src::copies::lib::__vector::vector::vector_f64;
use crate::src::copies::lib::istream::op_shr_i8_char_traits_i8_allocator_i8;
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::equal::equal_14bf;
use crate::test_::benchmarks::cpp::copies::lib::__vector::vector::vector_CacheInfo;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{
    CPUInfo, CPUInfo_CacheInfo, CPUInfo_Scaling, SystemInfo, SystemInfo_ASLR, system_info_aslr,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::DoNotOptimize_usize;
use crate::third_party::google_benchmark_chrome::src::src::cycleclock::Now;
use crate::third_party::google_benchmark_chrome::src::src::string_util::{
    StrCat_i8_array_ref_b779, StrCat_string_ref_f308,
    benchmark_StrCat_string_ref_i8_array_ref_string_ref_i8_array_ref_33_13545,
    benchmark_StrCat_string_ref_i8_array_ref_string_ref_i8_array_ref_33_4d9db,
    benchmark_StrCat_string_ref_i8_array_ref_string_ref_i8_array_ref_33_dfd22,
};
use crate::third_party::google_benchmark_chrome::src::src::timers::ChronoClockNow;
use crate::third_party::libc__::src::src::string::{stod, stoul};

pub unsafe fn PrintImp(out: *mut ostream) { op_shl_char_traits_i8(out, b'\n' as i8); }

pub unsafe fn PrintImp_i8_ptr(out: *mut ostream, f: *mut i8) {
    op_shl_char_traits_i8_i8_ptr(out, f);
    PrintImp(out);
}

pub unsafe fn local_PrintImp_i8_array_ref_ostream_ref_i8_array_ref_99_eb91c(out: *mut ostream, f: *const [i8; 15]) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    PrintImp(out);
}

pub unsafe fn PrintImp_i8_array_ref_54d4(
    out: *mut ostream,
    f: *const [i8; 26],
    rest: *mut string,
    rest_4: *const [i8; 15],
) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    local_PrintImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_99_5b9b7(out, rest, rest_4);
}

pub unsafe fn PrintImp_i8_array_ref_ecd5(
    out: *mut ostream,
    f: *const [i8; 26],
    rest: *mut string,
    rest_4: *const [i8; 5],
) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    local_PrintImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_99_1cb4e(out, rest, rest_4);
}

pub unsafe fn PrintImp_i8_array_ref_d779(
    out: *mut ostream,
    f: *const [i8; 26],
    rest: *mut string,
    rest_4: *const [i8; 6],
) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    local_PrintImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_99_2f489(out, rest, rest_4);
}

pub unsafe fn PrintImp_i8_array_ref_1895(
    out: *mut ostream,
    f: *const [i8; 28],
    rest: *mut string,
    rest_4: *const [i8; 6],
) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    local_PrintImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_99_2f489(out, rest, rest_4);
}

pub unsafe fn local_PrintImp_i8_array_ref_ostream_ref_i8_array_ref_99_7cc24(out: *mut ostream, f: *const [i8; 32]) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    PrintImp(out);
}

pub unsafe fn PrintImp_i8_array_ref_string_ref(out: *mut ostream, f: *const [i8; 43], rest: *mut string) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    PrintImp_string_ref(out, rest);
}

pub unsafe fn PrintImp_i8_array_ref_i8_ptr(out: *mut ostream, f: *const [i8; 50], rest: *mut *mut i8) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    PrintImp_i8_ptr(out, *rest);
}

pub unsafe fn local_PrintImp_i8_array_ref_ostream_ref_i8_array_ref_99_3b945(out: *mut ostream, f: *const [i8; 54]) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    PrintImp(out);
}

pub unsafe fn local_PrintImp_i8_array_ref_ostream_ref_i8_array_ref_99_82429(out: *mut ostream, f: *const [i8; 5]) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    PrintImp(out);
}

pub unsafe fn local_PrintImp_i8_array_ref_ostream_ref_i8_array_ref_99_79539(out: *mut ostream, f: *const [i8; 6]) {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    PrintImp(out);
}

pub unsafe fn local_PrintImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_99_5b9b7(
    out: *mut ostream,
    f: *mut string,
    rest: *const [i8; 15],
) {
    op_shl_i8_char_traits_i8_allocator_i8(out, f);
    local_PrintImp_i8_array_ref_ostream_ref_i8_array_ref_99_eb91c(out, rest);
}

pub unsafe fn local_PrintImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_99_1cb4e(
    out: *mut ostream,
    f: *mut string,
    rest: *const [i8; 5],
) {
    op_shl_i8_char_traits_i8_allocator_i8(out, f);
    local_PrintImp_i8_array_ref_ostream_ref_i8_array_ref_99_82429(out, rest);
}

pub unsafe fn local_PrintImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_99_2f489(
    out: *mut ostream,
    f: *mut string,
    rest: *const [i8; 6],
) {
    op_shl_i8_char_traits_i8_allocator_i8(out, f);
    local_PrintImp_i8_array_ref_ostream_ref_i8_array_ref_99_79539(out, rest);
}

pub unsafe fn PrintImp_string_ref(out: *mut ostream, f: *mut string) {
    op_shl_i8_char_traits_i8_allocator_i8(out, f);
    PrintImp(out);
}

pub unsafe fn PrintErrorAndDie_i8_array_ref_ad29(
    args: *const [i8; 26],
    args_2: *mut string,
    args_3: *const [i8; 15],
) -> ! {
    PrintImp_i8_array_ref_54d4(cerr.p(), args, args_2, args_3);
    ostream::__Cr_op_shl_fn_54236(cerr.p(), Some(flush_i8_char_traits_i8));
    exit(1)
}

pub unsafe fn PrintErrorAndDie_i8_array_ref_7a34(
    args: *const [i8; 26],
    args_2: *mut string,
    args_3: *const [i8; 5],
) -> ! {
    PrintImp_i8_array_ref_ecd5(cerr.p(), args, args_2, args_3);
    ostream::__Cr_op_shl_fn_54236(cerr.p(), Some(flush_i8_char_traits_i8));
    exit(1)
}

pub unsafe fn PrintErrorAndDie_i8_array_ref_0213(
    args: *const [i8; 26],
    args_2: *mut string,
    args_3: *const [i8; 6],
) -> ! {
    PrintImp_i8_array_ref_d779(cerr.p(), args, args_2, args_3);
    ostream::__Cr_op_shl_fn_54236(cerr.p(), Some(flush_i8_char_traits_i8));
    exit(1)
}

pub unsafe fn PrintErrorAndDie_i8_array_ref_ecbf(
    args: *const [i8; 28],
    args_2: *mut string,
    args_3: *const [i8; 6],
) -> ! {
    PrintImp_i8_array_ref_1895(cerr.p(), args, args_2, args_3);
    ostream::__Cr_op_shl_fn_54236(cerr.p(), Some(flush_i8_char_traits_i8));
    exit(1)
}

pub unsafe fn local_PrintErrorAndDie_i8_array_ref_i8_array_ref_105_4638d(args: *const [i8; 32]) -> ! {
    local_PrintImp_i8_array_ref_ostream_ref_i8_array_ref_99_7cc24(cerr.p(), args);
    ostream::__Cr_op_shl_fn_54236(cerr.p(), Some(flush_i8_char_traits_i8));
    exit(1)
}

pub unsafe fn PrintErrorAndDie_i8_array_ref_string_ref(args: *const [i8; 43], args_2: *mut string) -> ! {
    PrintImp_i8_array_ref_string_ref(cerr.p(), args, args_2);
    ostream::__Cr_op_shl_fn_54236(cerr.p(), Some(flush_i8_char_traits_i8));
    exit(1)
}

pub unsafe fn PrintErrorAndDie_i8_array_ref_i8_ptr(args: *const [i8; 50], args_2: *mut *mut i8) -> ! {
    PrintImp_i8_array_ref_i8_ptr(cerr.p(), args, args_2);
    ostream::__Cr_op_shl_fn_54236(cerr.p(), Some(flush_i8_char_traits_i8));
    exit(1)
}

pub unsafe fn local_PrintErrorAndDie_i8_array_ref_i8_array_ref_105_e4e2b(args: *const [i8; 54]) -> ! {
    local_PrintImp_i8_array_ref_ostream_ref_i8_array_ref_99_3b945(cerr.p(), args);
    ostream::__Cr_op_shl_fn_54236(cerr.p(), Some(flush_i8_char_traits_i8));
    exit(1)
}

pub unsafe fn ReadFromFile_i32(fname: *const string, arg: *mut i32) -> bool {
    *arg = 0;
    rt::large!(f, ifstream);
    ifstream::ctor(f, string::c_str(fname), ios_base::in_);
    let _f = rt::guard(f);
    if !ifstream::is_open(f) {
        return false;
    }
    istream::op_shr(f as *mut istream, arg);
    ios::good(rt::virtual_base_const::<ifstream, ios>(f, -3))
}

pub unsafe fn ReadFromFile_isize(fname: *const string, arg: *mut isize) -> bool {
    *arg = 0;
    rt::large!(f, ifstream);
    ifstream::ctor(f, string::c_str(fname), ios_base::in_);
    let _f = rt::guard(f);
    if !ifstream::is_open(f) {
        return false;
    }
    istream::op_shr_isize_ref(f as *mut istream, arg);
    ios::good(rt::virtual_base_const::<ifstream, ios>(f, -3))
}

pub unsafe fn ReadFromFile_string(fname: *const string, arg: *mut string) -> bool {
    {
        rt::temp!(t_1, string);
        string::ctor(t_1.p());
        string::__Cr_op_assign_string_ref_7549b(arg, t_1.live())
    };
    rt::large!(f, ifstream);
    ifstream::ctor(f, string::c_str(fname), ios_base::in_);
    let _f = rt::guard(f);
    if !ifstream::is_open(f) {
        return false;
    }
    op_shr_i8_char_traits_i8_allocator_i8(f as *mut istream, arg);
    ios::good(rt::virtual_base_const::<ifstream, ios>(f, -3))
}

pub unsafe fn CpuScaling(num_cpus: i32) -> CPUInfo_Scaling {
    // We don't have a valid CPU count, so don't even bother.
    if num_cpus <= 0 {
        return CPUInfo::UNKNOWN;
    }
    // On Linux, the CPUfreq subsystem exposes CPU information as files on the
    // local file system. If reading the exported files fails, then we may not be
    // running on Linux, so we silently ignore all the read errors.
    let mut res = rt::room!(string);
    string::ctor(&raw mut res);
    let _res = rt::guard(&raw mut res);
    let mut cpu: i32 = 0;
    while cpu < num_cpus {
        {
            let mut governor_file = rt::room!(string);
            StrCat_i8_array_ref_b779(
                &raw mut governor_file,
                c"/sys/devices/system/cpu/cpu".as_ptr() as *const [i8; 28],
                &raw mut cpu,
                c"/cpufreq/scaling_governor".as_ptr() as *const [i8; 26],
            );
            let _governor_file = rt::guard(&raw mut governor_file);
            if ReadFromFile_string(&raw const governor_file, &raw mut res)
                && !op_eq_i8_char_traits_i8_allocator_i8(&raw const res, c"performance".as_ptr())
            {
                return CPUInfo::ENABLED;
            }
        }
        cpu = cpu.wrapping_add(1);
    }
    CPUInfo::DISABLED
}

pub unsafe fn CountSetBitsInCPUMap(val: *mut string) -> i32 {
    let CountBits = CountSetBitsInCPUMap_Lambda { _empty: 0 };
    let mut pos: usize = 0;
    let mut total: i32 = 0;
    while {
        pos = string::find(val, b',' as i8, 0);
        pos
    } != usize::MAX
    {
        {
            rt::temp!(t_1, string);
            total = total.wrapping_add(CountSetBitsInCPUMap_Lambda::call(&raw const CountBits, {
                string::substr(t_1.p(), val, 0, pos);
                t_1.live()
            }));
        }
        {
            rt::temp!(t_2, string);
            string::substr(t_2.p(), val, pos.wrapping_add(1), usize::MAX);
            string::__Cr_op_assign_string_ref_7549b(val, t_2.live())
        };
    }
    if !string::empty(val) {
        {
            rt::temp!(t_3, string);
            total = total.wrapping_add(CountSetBitsInCPUMap_Lambda::call(&raw const CountBits, {
                string::__Cr_ctor_string_ref_366d5(t_3.p(), val);
                t_3.live()
            }));
        }
    }
    total
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountSetBitsInCPUMap_Lambda {
    pub _empty: u8,
}

impl CountSetBitsInCPUMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, part: *mut string) -> i32 {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"0x".as_ptr(), part);
            string::__Cr_op_assign_string_ref_7549b(part, t_1.live())
        };
        let mask = bitset_64::new_u64(stoul(part, std::ptr::null_mut::<usize>(), 16) as u64);
        mask.count() as i32
    }
}

pub unsafe fn GetCacheSizesFromKVFS(ret: *mut vector_CacheInfo) {
    *ret = vector_CacheInfo::new();
    let _res = rt::guard(ret);
    let mut dir = rt::room!(string);
    string::ctor_0(&raw mut dir, c"/sys/devices/system/cpu/cpu0/cache/".as_ptr(), rt::zeroed!(allocator_i8));
    let _dir = rt::guard(&raw mut dir);
    let mut idx: i32 = 0;
    loop {
        let mut info = rt::room!(CPUInfo_CacheInfo);
        CPUInfo_CacheInfo::ctor(&raw mut info);
        let _info = rt::guard(&raw mut info);
        let mut fpath = rt::room!(string);
        StrCat_string_ref_f308(
            &raw mut fpath,
            &raw mut dir,
            c"index".as_ptr() as *const [i8; 6],
            &mut { idx },
            c"/".as_ptr() as *const [i8; 2],
        );
        let _fpath = rt::guard(&raw mut fpath);
        idx = idx.wrapping_add(1);
        rt::large!(f, ifstream);
        {
            rt::temp!(t_1, string);
            benchmark_StrCat_string_ref_i8_array_ref_string_ref_i8_array_ref_33_4d9db(
                t_1.p(),
                &raw mut fpath,
                c"size".as_ptr() as *const [i8; 5],
            );
            ifstream::ctor(f, string::c_str(t_1.live()), ios_base::in_);
        }
        let _f = rt::guard(f);
        if !ifstream::is_open(f) {
            break;
        }
        let mut suffix = rt::room!(string);
        string::ctor(&raw mut suffix);
        let _suffix = rt::guard(&raw mut suffix);
        istream::op_shr(f as *mut istream, &raw mut info.size);
        if ios::fail(rt::virtual_base_const::<ifstream, ios>(f, -3)) {
            PrintErrorAndDie_i8_array_ref_ecbf(
                c"Failed while reading file '".as_ptr() as *const [i8; 28],
                &raw mut fpath,
                c"size'".as_ptr() as *const [i8; 6],
            );
        }
        if ios::good(rt::virtual_base_const::<ifstream, ios>(f, -3)) {
            op_shr_i8_char_traits_i8_allocator_i8(f as *mut istream, &raw mut suffix);
            if ios::bad(rt::virtual_base_const::<ifstream, ios>(f, -3)) {
                local_PrintErrorAndDie_i8_array_ref_i8_array_ref_105_e4e2b(
                    c"Invalid cache size format: failed to read size suffix".as_ptr() as *const [i8; 54],
                );
            } else if ios::to_bool(rt::virtual_base_const::<ifstream, ios>(f, -3))
                && !op_eq_i8_char_traits_i8_allocator_i8(&raw const suffix, c"K".as_ptr())
            {
                PrintErrorAndDie_i8_array_ref_string_ref(
                    c"Invalid cache size format: Expected bytes ".as_ptr() as *const [i8; 43],
                    &raw mut suffix,
                );
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const suffix, c"K".as_ptr()) {
                info.size = info.size.wrapping_mul(1024);
            }
        }
        if {
            rt::temp!(t_2, string);
            benchmark_StrCat_string_ref_i8_array_ref_string_ref_i8_array_ref_33_4d9db(
                t_2.p(),
                &raw mut fpath,
                c"type".as_ptr() as *const [i8; 5],
            );
            !ReadFromFile_string(t_2.live(), &raw mut info.type_)
        } {
            PrintErrorAndDie_i8_array_ref_7a34(
                c"Failed to read from file ".as_ptr() as *const [i8; 26],
                &raw mut fpath,
                c"type".as_ptr() as *const [i8; 5],
            );
        }
        if {
            rt::temp!(t_3, string);
            benchmark_StrCat_string_ref_i8_array_ref_string_ref_i8_array_ref_33_13545(
                t_3.p(),
                &raw mut fpath,
                c"level".as_ptr() as *const [i8; 6],
            );
            !ReadFromFile_i32(t_3.live(), &raw mut info.level_)
        } {
            PrintErrorAndDie_i8_array_ref_0213(
                c"Failed to read from file ".as_ptr() as *const [i8; 26],
                &raw mut fpath,
                c"level".as_ptr() as *const [i8; 6],
            );
        }
        let mut map_str = rt::room!(string);
        string::ctor(&raw mut map_str);
        let _map_str = rt::guard(&raw mut map_str);
        if {
            rt::temp!(t_4, string);
            benchmark_StrCat_string_ref_i8_array_ref_string_ref_i8_array_ref_33_dfd22(
                t_4.p(),
                &raw mut fpath,
                c"shared_cpu_map".as_ptr() as *const [i8; 15],
            );
            !ReadFromFile_string(t_4.live(), &raw mut map_str)
        } {
            PrintErrorAndDie_i8_array_ref_ad29(
                c"Failed to read from file ".as_ptr() as *const [i8; 26],
                &raw mut fpath,
                c"shared_cpu_map".as_ptr() as *const [i8; 15],
            );
        }
        {
            rt::temp!(t_5, string);
            string::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const map_str);
            info.num_sharing = CountSetBitsInCPUMap(t_5.live());
        }
        vector_CacheInfo::push_back(ret, &raw const info);
    }
    _res.forget();
}

pub unsafe fn GetCacheSizes(ret: *mut vector_CacheInfo) { GetCacheSizesFromKVFS(ret); }

pub unsafe fn GetSystemName(ret: *mut string) {
    rt::large!(hostname, [i8; 64]);
    let retVal = gethostname(hostname as *mut i8, 64);
    if retVal != 0 {
        string::ctor(ret);
    } else {
        string::ctor_0(ret, hostname as *const i8, rt::zeroed!(allocator_i8));
    }
}

pub unsafe fn GetASLR() -> SystemInfo_ASLR {
    let curr_personality = personality(0xffffffff);
    if (curr_personality & ADDR_NO_RANDOMIZE as i32) != 0 {
        system_info_aslr::DISABLED
    } else {
        system_info_aslr::ENABLED
    }
}

pub unsafe fn GetNumCPUsImpl() -> i32 {
    // Linux, Solaris, AIX, Haiku, WASM, etc.
    // Returns -1 in case of a failure.
    let num_cpu = sysconf(_SC_NPROCESSORS_ONLN as i32) as i32;
    if num_cpu < 0 {
        PrintErrorAndDie_i8_array_ref_i8_ptr(
            c"sysconf(_SC_NPROCESSORS_ONLN) failed with error: ".as_ptr() as *const [i8; 50],
            &mut strerror(*__errno_location()),
        );
    }
    num_cpu
}

pub unsafe fn GetNumCPUs() -> i32 {
    let mut num_cpus = GetNumCPUsImpl();
    if num_cpus < 1 {
        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Unable to extract number of CPUs.\n".as_ptr());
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

impl rt::Destroy for ThreadAffinityGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadAffinityGuard) { ThreadAffinityGuard::dtor(this) }
}

impl ThreadAffinityGuard {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { reset_affinity: false };
        this.reset_affinity = Self::SetAffinity(&raw mut this);
        if !this.reset_affinity {
            op_shl_char_traits_i8_i8_ptr(
                cerr.p(),
                c"***WARNING*** Failed to set thread affinity. Estimated CPU frequency may be incorrect.\n".as_ptr(),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).reset_affinity {
            return;
        }
        local_PrintErrorAndDie_i8_array_ref_i8_array_ref_105_4638d(
            c"Failed to reset thread affinity".as_ptr() as *const [i8; 32]
        )
    }

    #[inline]
    pub unsafe fn SetAffinity(this: *mut Self) -> bool { false }
}

pub unsafe fn GetCPUCyclesPerSecond(scaling: CPUInfo_Scaling) -> f64 {
    // Currently, scaling is only used on linux path here,
    // suppress diagnostics about it being unused on other paths.
    let mut freq: isize = 0;
    // If the kernel is exporting the tsc frequency use that. There are issues
    // where cpuinfo_max_freq cannot be relied on because the BIOS may be
    // exporintg an invalid p-state (on x86) or p-states may be used to put the
    // processor in a new mode (turbo mode). Essentially, those frequencies
    // cannot always be relied upon. The same reasons apply to /proc/cpuinfo as
    // well.
    if {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        string::ctor_0(t_1.p(), c"/sys/devices/system/cpu/cpu0/tsc_freq_khz".as_ptr(), rt::zeroed!(allocator_i8));
        ReadFromFile_isize(t_1.live(), &raw mut freq)
            || (scaling as i32 == CPUInfo::DISABLED as i32
                && ReadFromFile_isize(
                    {
                        string::ctor_0(
                            t_2.p(),
                            c"/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    &raw mut freq,
                ))
            || ReadFromFile_isize(
                {
                    string::ctor_0(
                        t_3.p(),
                        c"/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq".as_ptr(),
                        rt::zeroed!(allocator_i8),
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
    rt::large!(f, ifstream);
    ifstream::ctor(f, c"/proc/cpuinfo".as_ptr(), ios_base::in_);
    let _f = rt::guard(f);
    if !ifstream::is_open(f) {
        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"failed to open /proc/cpuinfo\n".as_ptr());
        return error_value;
    }
    let StartsWithKey = GetCPUCyclesPerSecond_Lambda { _empty: 0 };
    let mut ln = rt::room!(string);
    string::ctor(&raw mut ln);
    let _ln = rt::guard(&raw mut ln);
    while ios::to_bool(rt::virtual_base_const::<istream, ios>(
        getline_i8_char_traits_i8_allocator_i8(f as *mut istream, &raw mut ln),
        -3,
    )) {
        if string::empty(&raw const ln) {
            continue;
        }
        let split_idx = string::find(&raw const ln, b':' as i8, 0);
        let mut value = rt::room!(string);
        string::ctor(&raw mut value);
        let _value = rt::guard(&raw mut value);
        if split_idx != usize::MAX {
            {
                rt::temp!(t_4, string);
                string::substr(t_4.p(), &raw const ln, split_idx.wrapping_add(1), usize::MAX);
                string::__Cr_op_assign_string_ref_7549b(&raw mut value, t_4.live())
            };
        }
        // When parsing the "cpu MHz" and "bogomips" (fallback) entries, we only
        // accept positive values. Some environments (virtual machines) report zero,
        // which would cause infinite looping in WallTime_Init.
        if {
            rt::temp!(t_5, string);
            string::ctor_0(t_5.p(), c"cpu MHz".as_ptr(), rt::zeroed!(allocator_i8));
            GetCPUCyclesPerSecond_Lambda::call(&raw const StartsWithKey, &raw const ln, t_5.live())
        } {
            if !string::empty(&raw const value) {
                let cycles_per_second: f64 = stod(&raw const value, std::ptr::null_mut::<usize>()) * 1000000.0;
                if cycles_per_second > 0.0 {
                    return cycles_per_second;
                }
            }
        } else if {
            rt::temp!(t_6, string);
            string::ctor_0(t_6.p(), c"bogomips".as_ptr(), rt::zeroed!(allocator_i8));
            GetCPUCyclesPerSecond_Lambda::call(&raw const StartsWithKey, &raw const ln, t_6.live())
        } {
            if !string::empty(&raw const value) {
                bogo_clock = stod(&raw const value, std::ptr::null_mut::<usize>()) * 1000000.0;
                if bogo_clock < 0.0 {
                    bogo_clock = error_value;
                }
            }
        }
    }
    if ios::bad(rt::virtual_base_const::<ifstream, ios>(f, -3)) {
        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Failure reading /proc/cpuinfo\n".as_ptr());
        return error_value;
    }
    if !ios::eof(rt::virtual_base_const::<ifstream, ios>(f, -3)) {
        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Failed to read to end of /proc/cpuinfo\n".as_ptr());
        return error_value;
    }
    ifstream::close(f);
    // If we found the bogomips clock, but nothing better, we'll use it (but
    // we're not happy about it); otherwise, fallback to the rough estimation
    // below.
    if bogo_clock >= 0.0 {
        return bogo_clock;
    }
    // Make sure to use the same cycle counter when starting and stopping the
    // cycle timer. We just pin the current thread to a cpu in the previous
    // affinity set.
    let _affinity_guard = rt::scoped(ThreadAffinityGuard::new());
    let start_time = ChronoClockNow();
    let start_ticks = Now();
    // Impose load instead of calling sleep() to make sure the cycle counter
    // works.
    let mut rng = minstd_rand::new(start_ticks as usize);
    let mut state: usize = 0;
    loop {
        minstd_rand::discard(&raw mut rng, GetCPUCyclesPerSecond_batch_size as u64);
        let v_7 = minstd_rand::call(&raw mut rng);
        state = state.wrapping_add(v_7);
        if !(ChronoClockNow() - start_time < GetCPUCyclesPerSecond_estimate_time_s) {
            break;
        }
    }
    DoNotOptimize_usize(&raw mut state);
    let end_ticks = Now();
    let end_time = ChronoClockNow();
    end_ticks.wrapping_sub(start_ticks) as f64 / (end_time - start_time)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetCPUCyclesPerSecond_Lambda {
    pub _empty: u8,
}

impl GetCPUCyclesPerSecond_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, Value: *const string, Key: *const string) -> bool {
        if string::size(Key) > string::size(Value) {
            return false;
        }
        let Cmp = GetCPUCyclesPerSecond_Lambda_call_Lambda { _empty: 0 };
        equal_14bf(string::begin_const(Key), string::end_const(Key), string::begin_const(Value), Cmp)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetCPUCyclesPerSecond_Lambda_call_Lambda {
    pub _empty: u8,
}

impl GetCPUCyclesPerSecond_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, X: i8, Y: i8) -> bool { tolower(X as i32) == tolower(Y as i32) }
}

pub const GetCPUCyclesPerSecond_estimate_time_s: f64 = 1.0;

pub const GetCPUCyclesPerSecond_batch_size: usize = 10000;

pub unsafe fn GetLoadAvg(ret: *mut vector_f64) {
    vector_f64::ctor_f64_ref(ret, GetLoadAvg_kMaxSamples as usize, &0.0);
    let _res = rt::guard(ret);
    let nelem = getloadavg(vector_f64::data(ret), GetLoadAvg_kMaxSamples);
    if nelem < 1 {
        vector_f64::clear(ret);
    } else {
        vector_f64::resize(ret, nelem as usize);
    }
    _res.forget();
}

pub const GetLoadAvg_kMaxSamples: i32 = 3;

impl CPUInfo {
    pub unsafe fn Get() -> *const Self {
        if CPUInfo_Get_info_guard.begin() {
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1);
            *CPUInfo_Get_info.p() = p_1;
            CPUInfo_Get_info_guard.end();
        }
        *CPUInfo_Get_info.p()
    }
}

pub static CPUInfo_Get_info: rt::Global<*const CPUInfo> = rt::Global::zeroed();

pub static CPUInfo_Get_info_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CPUInfo {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).num_cpus = GetNumCPUs();
        (*this).scaling = CpuScaling((*this).num_cpus);
        (*this).cycles_per_second = GetCPUCyclesPerSecond((*this).scaling);
        GetCacheSizes(&raw mut (*this).caches);
        GetLoadAvg(&raw mut (*this).load_avg);
    }
}

impl SystemInfo {
    pub unsafe fn Get() -> *const Self {
        if SystemInfo_Get_info_guard.begin() {
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1);
            *SystemInfo_Get_info.p() = p_1;
            SystemInfo_Get_info_guard.end();
        }
        *SystemInfo_Get_info.p()
    }
}

pub static SystemInfo_Get_info: rt::Global<*const SystemInfo> = rt::Global::zeroed();

pub static SystemInfo_Get_info_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SystemInfo {
    pub unsafe fn ctor(this: *mut Self) {
        GetSystemName(&raw mut (*this).name);
        (*this).ASLRStatus = GetASLR();
    }
}
