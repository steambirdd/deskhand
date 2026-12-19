use std::{collections::HashMap, os::windows::io::OwnedHandle};

use deskhand_core::{Context, Error, Result};
use deskhand_win32::{adopt, raw};
use windows::Win32::{
    Foundation::FILETIME,
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
        },
        SystemInformation::GetSystemTimeAsFileTime,
        Threading::GetProcessTimes,
    },
};

use crate::process::open_for_query;

const MAX_DEPTH: usize = 32;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcessTable(HashMap<u32, ProcessEntry>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct ProcessEntry {
    parent: u32,
    created: u64,
}

impl ProcessTable {
    pub fn read() -> Result<Self> {
        let snapshot = process_snapshot()?;
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut table = HashMap::new();
        let mut more = unsafe { Process32FirstW(raw(&snapshot), &raw mut entry) }.is_ok();
        while more {
            let created = process_creation_time(entry.th32ProcessID).unwrap_or(0);
            table.insert(entry.th32ProcessID, ProcessEntry { parent: entry.th32ParentProcessID, created });
            more = unsafe { Process32NextW(raw(&snapshot), &raw mut entry) }.is_ok();
        }
        Ok(Self(table))
    }

    pub fn descends_from(&self, pid: u32, root: u32, started_since: u64) -> bool {
        let mut current = pid;
        for _ in 0..MAX_DEPTH {
            let Some(entry) = self.0.get(&current) else { return false };
            if entry.created < started_since {
                return false;
            }
            if entry.parent == root {
                return true;
            }
            if entry.parent == 0 || entry.parent == current {
                return false;
            }
            current = entry.parent;
        }
        false
    }
}

pub fn system_time_now() -> u64 {
    filetime_value(unsafe { GetSystemTimeAsFileTime() })
}

fn process_snapshot() -> Result<OwnedHandle> {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }.context("listing processes")?;
    unsafe { adopt(snapshot) }.ok_or_else(|| Error::internal("listing processes: Windows returned no snapshot"))
}

fn process_creation_time(pid: u32) -> Option<u64> {
    let process = open_for_query(pid)?;
    let mut created = FILETIME::default();
    let mut exited = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    unsafe { GetProcessTimes(raw(&process), &raw mut created, &raw mut exited, &raw mut kernel, &raw mut user) }
        .ok()?;
    Some(filetime_value(created))
}

const fn filetime_value(time: FILETIME) -> u64 {
    ((time.dwHighDateTime as u64) << 32) | time.dwLowDateTime as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(entries: &[(u32, u32, u64)]) -> ProcessTable {
        ProcessTable(entries.iter().map(|&(pid, parent, created)| (pid, ProcessEntry { parent, created })).collect())
    }

    #[test]
    fn children_and_grandchildren_of_a_launch_descend_from_it_even_after_it_exits() {
        let processes = table(&[(40, 30, 120), (41, 40, 130), (50, 7, 125)]);
        assert!(processes.descends_from(40, 30, 100));
        assert!(processes.descends_from(41, 30, 100));
        assert!(!processes.descends_from(50, 30, 100));
    }

    #[test]
    fn processes_older_than_the_launch_never_descend_from_it() {
        let reused = table(&[(40, 30, 90)]);
        assert!(!reused.descends_from(40, 30, 100));
        let stale_link = table(&[(41, 40, 130), (40, 30, 90)]);
        assert!(!stale_link.descends_from(41, 30, 100));
        let unknown_age = table(&[(42, 30, 0)]);
        assert!(!unknown_age.descends_from(42, 30, 100));
    }

    #[test]
    fn unknown_processes_and_loops_end_the_walk() {
        assert!(!table(&[]).descends_from(40, 30, 0));
        assert!(!table(&[(40, 40, 120)]).descends_from(40, 30, 100));
        assert!(!table(&[(40, 41, 120), (41, 40, 120)]).descends_from(40, 30, 100));
        assert!(!table(&[(40, 0, 120)]).descends_from(40, 30, 100));
    }

    #[test]
    fn file_times_join_their_halves() {
        assert_eq!(filetime_value(FILETIME { dwLowDateTime: 2, dwHighDateTime: 1 }), (1 << 32) | 2);
        assert!(system_time_now() > 0);
    }
}
