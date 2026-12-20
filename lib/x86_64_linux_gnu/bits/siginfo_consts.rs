// siginfo constants.  Linux version.
// Copyright (C) 1997-2020 Free Software Foundation, Inc.
// This file is part of the GNU C Library.
//
// The GNU C Library is free software; you can redistribute it and/or
// modify it under the terms of the GNU Lesser General Public
// License as published by the Free Software Foundation; either
// version 2.1 of the License, or (at your option) any later version.
//
// The GNU C Library is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
// Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with the GNU C Library; if not, see
// <https://www.gnu.org/licenses/>.
//
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/siginfo-consts.h

// Most of these constants are uniform across all architectures, but there
// is one exception.

/// Values for `si_code'.  Positive values are reserved for kernel-generated
/// signals.
pub type Enum_35 = i32;
pub const SI_ASYNCNL: Enum_35 = -60;
pub const SI_DETHREAD: Enum_35 = -7;
pub const SI_TKILL: Enum_35 = -6;
pub const SI_SIGIO: Enum_35 = -5;
pub const SI_ASYNCIO: Enum_35 = -4;
pub const SI_MESGQ: Enum_35 = -3;
pub const SI_TIMER: Enum_35 = -2;
pub const SI_QUEUE: Enum_35 = -1;
pub const SI_USER: Enum_35 = 0;
pub const SI_KERNEL: Enum_35 = 0x80;

/// `si_code' values for SIGILL signal.
pub type Enum_71 = u32;
pub const ILL_ILLOPC: Enum_71 = 1;
pub const ILL_ILLOPN: Enum_71 = 2;
pub const ILL_ILLADR: Enum_71 = 3;
pub const ILL_ILLTRP: Enum_71 = 4;
pub const ILL_PRVOPC: Enum_71 = 5;
pub const ILL_PRVREG: Enum_71 = 6;
pub const ILL_COPROC: Enum_71 = 7;
pub const ILL_BADSTK: Enum_71 = 8;
pub const ILL_BADIADDR: Enum_71 = 9;

/// `si_code' values for SIGFPE signal.
pub type Enum_94 = u32;
pub const FPE_INTDIV: Enum_94 = 1;
pub const FPE_INTOVF: Enum_94 = 2;
pub const FPE_FLTDIV: Enum_94 = 3;
pub const FPE_FLTOVF: Enum_94 = 4;
pub const FPE_FLTUND: Enum_94 = 5;
pub const FPE_FLTRES: Enum_94 = 6;
pub const FPE_FLTINV: Enum_94 = 7;
pub const FPE_FLTSUB: Enum_94 = 8;
pub const FPE_FLTUNK: Enum_94 = 14;
pub const FPE_CONDTRAP: Enum_94 = 15;

/// `si_code' values for SIGSEGV signal.
pub type Enum_119 = u32;
pub const SEGV_MAPERR: Enum_119 = 1;
pub const SEGV_ACCERR: Enum_119 = 2;
pub const SEGV_BNDERR: Enum_119 = 3;
pub const SEGV_PKUERR: Enum_119 = 4;
pub const SEGV_ACCADI: Enum_119 = 5;
pub const SEGV_ADIDERR: Enum_119 = 6;
pub const SEGV_ADIPERR: Enum_119 = 7;

/// `si_code' values for SIGBUS signal.
pub type Enum_138 = u32;
pub const BUS_ADRALN: Enum_138 = 1;
pub const BUS_ADRERR: Enum_138 = 2;
pub const BUS_OBJERR: Enum_138 = 3;
pub const BUS_MCEERR_AR: Enum_138 = 4;
pub const BUS_MCEERR_AO: Enum_138 = 5;

/// `si_code' values for SIGCHLD signal.
pub type Enum_172 = u32;
pub const CLD_EXITED: Enum_172 = 1;
pub const CLD_KILLED: Enum_172 = 2;
pub const CLD_DUMPED: Enum_172 = 3;
pub const CLD_TRAPPED: Enum_172 = 4;
pub const CLD_STOPPED: Enum_172 = 5;
pub const CLD_CONTINUED: Enum_172 = 6;
