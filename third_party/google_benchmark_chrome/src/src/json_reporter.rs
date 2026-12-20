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
// From third_party/google_benchmark_chrome/src/src/json_reporter.cc

use crate::lib::iomanip::{print___iom_t5, setprecision_2};
use crate::lib::ios::scientific;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{
    MapConstIteratorCounter, MapIteratorStringConst, MapStringBasicStringString, UserCounters, ne,
    ne_tree_const_iterator,
};
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeCounter, TreeNodeStringConst};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::MemoryManager;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporter, BenchmarkReporterContext, BenchmarkReporterRun, JSONReporter, RunType,
    get_time_unit_string,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{Skipped, StatisticUnit};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{
    CPUInfoScaling, CacheInfo, SystemInfoASLR,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::{get_benchmark_version, get_global_context};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::complexity::get_big_o_string;
use crate::third_party::google_benchmark_chrome::src::src::reporter::EXECUTABLE_NAME;
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_format;
use crate::third_party::google_benchmark_chrome::src::src::timers::local_date_time_string;
use crate::third_party::libc__::src::src::string::to_string_isize;
use rt::offset_of;

pub unsafe fn str_escape(ret: *mut string, s: *const string) {
    *ret = string::new();
    let _tmp = rt::guard(ret);
    string::reserve(ret, string::size(s));
    for c in rt::values(string::begin(s).__i, string::end(s).__i) {
        match c as u8 {
            8 => {
                string::add_assign_2(ret, c"\\b".as_ptr());
            }
            12 => {
                string::add_assign_2(ret, c"\\f".as_ptr());
            }
            b'\n' => {
                string::add_assign_2(ret, c"\\n".as_ptr());
            }
            b'\r' => {
                string::add_assign_2(ret, c"\\r".as_ptr());
            }
            b'\t' => {
                string::add_assign_2(ret, c"\\t".as_ptr());
            }
            b'\\' => {
                string::add_assign_2(ret, c"\\\\".as_ptr());
            }
            b'"' => {
                string::add_assign_2(ret, c"\\\"".as_ptr());
            }
            _ => {
                string::add_assign_i8(ret, c);
            }
        }
    }
    core::mem::forget(_tmp);
}

pub unsafe fn format_kv(ret: *mut string, key: *const string, value: *const string) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        str_format(
            ret,
            c"\"%s\": \"%s\"".as_ptr(),
            rt::va!(
                string::c_str({
                    str_escape(t.p(), key);
                    t.live()
                }),
                string::c_str({
                    str_escape(t_2.p(), value);
                    t_2.live()
                })
            ),
        );
    }
}

pub unsafe fn format_kv_str(ret: *mut string, key: *const string, value: *const i8) {
    {
        rt::temp!(t, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        str_format(
            ret,
            c"\"%s\": \"%s\"".as_ptr(),
            rt::va!(
                string::c_str({
                    str_escape(t.p(), key);
                    t.live()
                }),
                string::c_str({
                    str_escape(t_2.p(), {
                        *t_3.p() = string::with_s(value, rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                    t_2.live()
                })
            ),
        );
    }
}

pub unsafe fn format_kv_bool(ret: *mut string, key: *const string, value: bool) {
    {
        rt::temp!(t, string);
        str_format(
            ret,
            c"\"%s\": %s".as_ptr(),
            rt::va!(
                string::c_str({
                    str_escape(t.p(), key);
                    t.live()
                }),
                if value { c"true".as_ptr() } else { c"false".as_ptr() }
            ),
        );
    }
}

pub unsafe fn format_kv_isize(ret: *mut string, key: *const string, value: isize) {
    rt::object!(ss = stringstream::construct());
    // We really want to just dump the integer as-is,
    // without the system locale interfering.
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        print_string(
            print_str(
                print_string(
                    print_i8((ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, b'"' as i8),
                    {
                        str_escape(t.p(), key);
                        t.live()
                    },
                ),
                c"\": ".as_ptr(),
            ),
            {
                to_string_isize(t_2.p(), value);
                t_2.live()
            },
        );
    }
    stringstream::str(ret, ss);
}

pub unsafe fn format_kv_i32(ret: *mut string, key: *const string, value: i32) {
    format_kv_isize(ret, key, value as isize);
}

pub unsafe fn format_kv_f64(ret: *mut string, key: *const string, value: f64) {
    rt::object!(ss = stringstream::construct());
    {
        rt::temp!(t, string);
        print_str(
            print_string(
                print_i8((ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, b'"' as i8),
                {
                    str_escape(t.p(), key);
                    t.live()
                },
            ),
            c"\": ".as_ptr(),
        );
    }
    if isnan_f64(value) {
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                if value < 0.0 { c"-".as_ptr() } else { rt::EMPTY.as_ptr() },
            ),
            c"NaN".as_ptr(),
        );
    } else if isinf_f64(value) {
        print_str(
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                if value < 0.0 { c"-".as_ptr() } else { rt::EMPTY.as_ptr() },
            ),
            c"Infinity".as_ptr(),
        );
    } else {
        let max_digits10: i32 = 17;
        let max_fractional_digits10 = max_digits10 - 1;
        ostream::shl_f64(
            print___iom_t5(
                ostream::shl_2(
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    Some(scientific),
                ),
                setprecision_2(max_fractional_digits10),
            ),
            value,
        );
    }
    stringstream::str(ret, ss);
}

pub unsafe fn round_double(v: f64) -> isize { rt::math::lround(v) as isize }

impl JSONReporter {
    pub unsafe fn report_context(this: *mut Self, context: *const BenchmarkReporterContext) -> bool {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        print_str(out, c"{\n".as_ptr());
        rt::scoped!(string, inner_indent = string::with_n(2, b' ' as i8, rt::zeroed!(allocator<i8>)));
        // Open context block and print context information.
        print_str(print_string(out, &raw const inner_indent), c"\"context\": {\n".as_ptr());
        rt::scoped!(string, indent = string::with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>)));
        rt::object!(string, walltime_value = local_date_time_string());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"date".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        walltime_value,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"host_name".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        &raw const (*(*context).sys_info).name,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if !(*EXECUTABLE_NAME.p()).is_null() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv_str(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"executable".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            *EXECUTABLE_NAME.p(),
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        let info = (*context).cpu_info;
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"num_cpus".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        (*info).num_cpus as isize,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"mhz_per_cpu".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        round_double((*info).cycles_per_second / 1000000.0),
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if !matches!((*info).scaling, CPUInfoScaling::UNKNOWN) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv_bool(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"cpu_scaling_enabled".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            matches!((*info).scaling, CPUInfoScaling::ENABLED),
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        let sysinfo = (*context).sys_info;
        if !matches!((*sysinfo).aslr_status, SystemInfoASLR::UNKNOWN) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv_bool(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"aslr_enabled".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            matches!((*sysinfo).aslr_status, SystemInfoASLR::ENABLED),
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        print_str(print_string(out, &raw const indent), c"\"caches\": [\n".as_ptr());
        string::assign_move(
            &raw mut indent,
            &mut rt::scoped(string::with_n(6, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
        );
        rt::scoped!(string, cache_indent = string::with_n(8, b' ' as i8, rt::zeroed!(allocator<i8>)));
        let mut i: usize = 0;
        while i < vector::<CacheInfo, allocator<CacheInfo>>::size(&raw const (*info).caches) {
            let ci = vector::<CacheInfo, allocator<CacheInfo>>::index(&raw const (*info).caches, i);
            print_str(print_string(out, &raw const indent), c"{\n".as_ptr());
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const cache_indent), {
                        format_kv(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"type".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            &raw const (*ci).type_,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const cache_indent), {
                        format_kv_isize(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"level".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            (*ci).level_ as isize,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const cache_indent), {
                        format_kv_isize(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"size".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            (*ci).size as isize,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const cache_indent), {
                        format_kv_isize(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"num_sharing".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            (*ci).num_sharing as isize,
                        );
                        t_2.live()
                    }),
                    c"\n".as_ptr(),
                );
            }
            print_str(print_string(out, &raw const indent), c"}".as_ptr());
            if i != vector::<CacheInfo, allocator<CacheInfo>>::size(&raw const (*info).caches).wrapping_sub(1) {
                print_str(out, c",".as_ptr());
            }
            print_str(out, c"\n".as_ptr());
            i += 1;
        }
        string::assign_move(
            &raw mut indent,
            &mut rt::scoped(string::with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>))).0,
        );
        print_str(print_string(out, &raw const indent), c"],\n".as_ptr());
        print_str(print_string(out, &raw const indent), c"\"load_avg\": [".as_ptr());
        let mut it = vector::<f64, allocator<f64>>::begin(&raw const (*info).load_avg);
        while !eq_wrap_iter_wrap_iter::<f64>(it, vector::<f64, allocator<f64>>::end(&raw const (*info).load_avg)) {
            ostream::shl_f64(out, *__wrap_iter::<*const f64>::post_inc(&raw mut it, 0).deref());
            if !eq_wrap_iter_wrap_iter::<f64>(it, vector::<f64, allocator<f64>>::end(&raw const (*info).load_avg)) {
                print_str(out, c",".as_ptr());
            }
        }
        print_str(out, c"],\n".as_ptr());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            print_string(print_string(out, &raw const indent), {
                format_kv(
                    t_3.p(),
                    {
                        *t.p() = string::with_s(c"library_version".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        get_benchmark_version(t_2.p());
                        t_2.live()
                    },
                );
                t_3.live()
            });
        }
        print_str(out, c",\n".as_ptr());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_string(print_string(out, &raw const indent), {
                format_kv_str(
                    t_2.p(),
                    {
                        *t.p() = string::with_s(c"library_build_type".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    BUILD_TYPE.p() as *const i8,
                );
                t_2.live()
            });
        }
        print_str(out, c",\n".as_ptr());
        // NOTE: our json schema is not strictly tied to the library version!
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_string(print_string(out, &raw const indent), {
                format_kv_i32(
                    t_2.p(),
                    {
                        *t.p() = string::with_s(c"json_schema_version".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    1,
                );
                t_2.live()
            });
        }
        let global_context = *get_global_context();
        if !global_context.is_null() {
            let mut begin = MapStringBasicStringString::begin_mut_3(global_context);
            let end = MapStringBasicStringString::end_mut_2(global_context);
            while ne::<string, string, TreeNodeStringConst>(begin, end) {
                let kv = MapIteratorStringConst::deref(&raw const begin) as *const pair<string, string>;
                print_str(out, c",\n".as_ptr());
                {
                    rt::temp!(t, string);
                    print_string(print_string(out, &raw const indent), {
                        format_kv(t.p(), &raw const (*kv).first, &raw const (*kv).second);
                        t.live()
                    });
                }
                MapIteratorStringConst::inc(&raw mut begin);
            }
        }
        print_str(out, c"\n".as_ptr());
        // Close context block and open the list of benchmarks.
        print_str(print_string(out, &raw const inner_indent), c"},\n".as_ptr());
        print_str(print_string(out, &raw const inner_indent), c"\"benchmarks\": [\n".as_ptr());
        true
    }
}

pub static BUILD_TYPE: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"release"));

impl JSONReporter {
    pub unsafe fn report_runs(
        this: *mut Self,
        reports: *const vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
    ) {
        if vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::empty(reports) {
            return;
        }
        rt::scoped!(string, indent = string::with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>)));
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        if !(*this).first_report {
            print_str(out, c",\n".as_ptr());
        }
        (*this).first_report = false;
        let mut it = vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::begin(reports);
        while !eq_wrap_iter_wrap_iter::<BenchmarkReporterRun>(
            it,
            vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::end(reports),
        ) {
            print_str(print_string(out, &raw const indent), c"{\n".as_ptr());
            Self::print_run_data(this, it.deref());
            print_i8(print_string(out, &raw const indent), b'}' as i8);
            let mut it_cp = it;
            let p = __wrap_iter::<*const BenchmarkReporterRun>::inc(&raw mut it_cp)
                as *const __wrap_iter<*const BenchmarkReporterRun>;
            let a = vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::end(reports);
            if !eq_wrap_iter_wrap_iter::<BenchmarkReporterRun>(*p, a) {
                print_str(out, c",\n".as_ptr());
            }
            __wrap_iter::<*const BenchmarkReporterRun>::inc(&raw mut it);
        }
    }

    pub unsafe fn finalize(this: *mut Self) {
        // Close the list of benchmarks and the top level object.
        print_str(BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter), c"\n  ]\n}\n".as_ptr());
    }

    pub unsafe fn print_run_data(this: *mut Self, run: *const BenchmarkReporterRun) {
        rt::scoped!(string, indent = string::with_n(6, b' ' as i8, rt::zeroed!(allocator<i8>)));
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv(
                        t_3.p(),
                        {
                            *t.p() = string::with_s(c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            BenchmarkReporterRun::benchmark_name(t_2.p(), run);
                            t_2.live()
                        },
                    );
                    t_3.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"family_index".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        (*run).family_index,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"per_family_instance_index".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        (*run).per_family_instance_index,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv(
                        t_3.p(),
                        {
                            *t.p() = string::with_s(c"run_name".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            BenchmarkName::str(t_2.p(), &raw const (*run).run_name);
                            t_2.live()
                        },
                    );
                    t_3.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv_str(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"run_type".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        match (*run).run_type {
                            RunType::RT_Iteration => c"iteration".as_ptr(),
                            RunType::RT_Aggregate => c"aggregate".as_ptr(),
                        },
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"repetitions".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        (*run).repetitions,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if !matches!((*run).run_type, RunType::RT_Aggregate) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv_isize(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"repetition_index".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            (*run).repetition_index,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_string(out, &raw const indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"threads".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        (*run).threads,
                    );
                    t_2.live()
                }),
                c",\n".as_ptr(),
            );
        }
        if matches!((*run).run_type, RunType::RT_Aggregate) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"aggregate_name".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            &raw const (*run).aggregate_name,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv_str(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"aggregate_unit".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            match (*run).aggregate_unit {
                                StatisticUnit::Time => c"time".as_ptr(),
                                StatisticUnit::Percentage => c"percentage".as_ptr(),
                            },
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        if matches!((*run).skipped, Skipped::SkippedWithError) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv_bool(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"error_occurred".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            true,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"error_message".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            &raw const (*run).skip_message,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        } else if matches!((*run).skipped, Skipped::SkippedWithMessage) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv_bool(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"skipped".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            true,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"skip_message".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            &raw const (*run).skip_message,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
        }
        if !(*run).report_big_o && !(*run).report_rms {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv_isize(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"iterations".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            (*run).iterations,
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            if !matches!((*run).run_type, RunType::RT_Aggregate) || matches!((*run).aggregate_unit, StatisticUnit::Time)
            {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    print_str(
                        print_string(print_string(out, &raw const indent), {
                            format_kv_f64(
                                t_2.p(),
                                {
                                    *t.p() = string::with_s(c"real_time".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t.live()
                                },
                                BenchmarkReporterRun::get_adjusted_real_time(run),
                            );
                            t_2.live()
                        }),
                        c",\n".as_ptr(),
                    );
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    print_string(print_string(out, &raw const indent), {
                        format_kv_f64(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"cpu_time".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            BenchmarkReporterRun::get_adjusted_cpu_time(run),
                        );
                        t_2.live()
                    });
                }
            } else {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    print_str(
                        print_string(print_string(out, &raw const indent), {
                            format_kv_f64(
                                t_2.p(),
                                {
                                    *t.p() = string::with_s(c"real_time".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t.live()
                                },
                                (*run).real_accumulated_time,
                            );
                            t_2.live()
                        }),
                        c",\n".as_ptr(),
                    );
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    print_string(print_string(out, &raw const indent), {
                        format_kv_f64(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"cpu_time".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            (*run).cpu_accumulated_time,
                        );
                        t_2.live()
                    });
                }
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_string(print_string(print_str(out, c",\n".as_ptr()), &raw const indent), {
                    format_kv_str(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"time_unit".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        get_time_unit_string((*run).time_unit),
                    );
                    t_2.live()
                });
            }
        } else if (*run).report_big_o {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv_f64(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"cpu_coefficient".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            BenchmarkReporterRun::get_adjusted_cpu_time(run),
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv_f64(
                            t_2.p(),
                            {
                                *t.p() = string::with_s(c"real_coefficient".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            BenchmarkReporterRun::get_adjusted_real_time(run),
                        );
                        t_2.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_str(
                    print_string(print_string(out, &raw const indent), {
                        format_kv(
                            t_3.p(),
                            {
                                *t.p() = string::with_s(c"big_o".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            {
                                get_big_o_string(t_2.p(), (*run).complexity);
                                t_2.live()
                            },
                        );
                        t_3.live()
                    }),
                    c",\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_string(print_string(out, &raw const indent), {
                    format_kv_str(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"time_unit".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        get_time_unit_string((*run).time_unit),
                    );
                    t_2.live()
                });
            }
        } else if (*run).report_rms {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_string(print_string(out, &raw const indent), {
                    format_kv_f64(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"rms".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        BenchmarkReporterRun::get_adjusted_cpu_time(run),
                    );
                    t_2.live()
                });
            }
        }
        let mut begin = UserCounters::begin(&raw const (*run).counters);
        let end = UserCounters::end(&raw const (*run).counters);
        while ne_tree_const_iterator::<string, Counter, TreeNodeCounter>(begin, end) {
            let c = MapConstIteratorCounter::deref(&raw const begin);
            {
                rt::temp!(t, string);
                print_string(print_string(print_str(out, c",\n".as_ptr()), &raw const indent), {
                    format_kv_f64(t.p(), &raw const (*c).first, *Counter::to_f64(&raw const (*c).second));
                    t.live()
                });
            }
            MapConstIteratorCounter::inc(&raw mut begin);
        }
        if (*run).memory_result.memory_iterations > 0 {
            let memory_result = &raw const (*run).memory_result;
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_string(print_string(print_str(out, c",\n".as_ptr()), &raw const indent), {
                    format_kv_f64(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"allocs_per_iter".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        (*run).allocs_per_iter,
                    );
                    t_2.live()
                });
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_string(print_string(print_str(out, c",\n".as_ptr()), &raw const indent), {
                    format_kv_isize(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"max_bytes_used".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        (*memory_result).max_bytes_used,
                    );
                    t_2.live()
                });
            }
            let indent = &raw mut indent;
            let report_if_present = move |label: *const string, val: isize| {
                if val != MemoryManager::TOMBSTONE_VALUE {
                    {
                        rt::temp!(t, string);
                        print_string(print_string(print_str(out, c",\n".as_ptr()), indent), {
                            format_kv_isize(t.p(), label, val);
                            t.live()
                        });
                    }
                }
            };
            report_if_present(
                &rt::scoped(string::with_s(c"total_allocated_bytes".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                (*memory_result).total_allocated_bytes,
            );
            report_if_present(
                &rt::scoped(string::with_s(c"net_heap_growth".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                (*memory_result).net_heap_growth,
            );
        }
        if !string::empty(&raw const (*run).report_label) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_string(print_string(print_str(out, c",\n".as_ptr()), &raw const indent), {
                    format_kv(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"label".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        &raw const (*run).report_label,
                    );
                    t_2.live()
                });
            }
        }
        print_i8(out, b'\n' as i8);
    }

    pub unsafe fn list(this: *mut Self, benchmarks: *const vector<BenchmarkInstance, allocator<BenchmarkInstance>>) {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        rt::scoped!(string, inner_indent = string::with_n(2, b' ' as i8, rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, indent = string::with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, entry_indent = string::with_n(6, b' ' as i8, rt::zeroed!(allocator<i8>)));
        // Mirror the structure of the regular output so that consumers can read
        // the names from the same "benchmarks" array in both modes.
        print_str(
            print_string(print_str(out, c"{\n".as_ptr()), &raw const inner_indent),
            c"\"benchmarks\": [".as_ptr(),
        );
        let mut first = true;
        for benchmark in rt::each(
            vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::begin(benchmarks).__i,
            vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::end(benchmarks).__i,
        ) {
            print_str(
                print_string(print_str(out, if first { c"\n".as_ptr() } else { c",\n".as_ptr() }), &raw const indent),
                c"{\n".as_ptr(),
            );
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_str(
                    print_string(print_string(out, &raw const entry_indent), {
                        format_kv(
                            t_3.p(),
                            {
                                *t.p() = string::with_s(c"name".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            {
                                BenchmarkName::str(t_2.p(), BenchmarkInstance::name(benchmark));
                                t_2.live()
                            },
                        );
                        t_3.live()
                    }),
                    c"\n".as_ptr(),
                );
            }
            print_str(print_string(out, &raw const indent), c"}".as_ptr());
            first = false;
        }
        print_str(print_string(print_str(out, c"\n".as_ptr()), &raw const inner_indent), c"]\n}\n".as_ptr());
    }
}
