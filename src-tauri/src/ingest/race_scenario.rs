use std::collections::HashMap;
use std::io::Read;

use base64::Engine;
use flate2::read::{GzDecoder, ZlibDecoder};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone)]
pub struct HorseScenarioStats {
    pub finish_order: i32,
    pub finish_time_ms: u32,
    pub mid_race_order: Option<u8>,
    pub late_entry_order: Option<u8>,
    pub finish_hp: Option<u16>,
    pub hit_zero_hp: bool,
    pub start_delay_ms: u16,
    pub is_late_start: bool,
    pub rushed_ms: u32,
    pub had_duel: bool,
    /// Map of `skill_id -> (first_trigger_phase (0=Early,1=Mid,2=Late), activation_count)`
    pub skill_procs: HashMap<u32, (u8, u8)>,
}

#[derive(Debug, Clone)]
pub struct ParsedRoundScenario {
    pub course_length_m: u16,
    /// Indexed by `horse_idx` (`0..horse_num`, matching `frame_order - 1`).
    pub horses: Vec<HorseScenarioStats>,
}

struct BinaryCursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> BinaryCursor<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn ensure(&self, offset: usize, size: usize) -> AppResult<()> {
        offset
            .checked_add(size)
            .filter(|&end| end <= self.buf.len())
            .ok_or_else(|| {
                AppError::BinaryDecode(format!(
                    "Out-of-bounds read at offset={offset}, size={size}, len={}",
                    self.buf.len()
                ))
            })?;
        Ok(())
    }

    fn read_bytes(&mut self, len: usize) -> AppResult<&'a [u8]> {
        self.ensure(self.pos, len)?;
        let slice = &self.buf[self.pos..self.pos + len];
        self.pos += len;
        Ok(slice)
    }

    fn read_u8(&mut self) -> AppResult<u8> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_i8(&mut self) -> AppResult<i8> {
        Ok(self.read_u8()? as i8)
    }

    fn read_i16_le(&mut self) -> AppResult<i16> {
        let b: [u8; 2] = self.read_bytes(2)?.try_into().unwrap();
        Ok(i16::from_le_bytes(b))
    }

    fn read_u16_le(&mut self) -> AppResult<u16> {
        let b: [u8; 2] = self.read_bytes(2)?.try_into().unwrap();
        Ok(u16::from_le_bytes(b))
    }

    fn read_i32_le(&mut self) -> AppResult<i32> {
        let b: [u8; 4] = self.read_bytes(4)?.try_into().unwrap();
        Ok(i32::from_le_bytes(b))
    }

    fn read_f32_le(&mut self) -> AppResult<f32> {
        let b: [u8; 4] = self.read_bytes(4)?.try_into().unwrap();
        Ok(f32::from_le_bytes(b))
    }

    fn seek(&mut self, offset: usize) -> AppResult<()> {
        if offset > self.buf.len() {
            return Err(AppError::BinaryDecode(format!(
                "Seek out of bounds: {offset} > {}",
                self.buf.len()
            )));
        }
        self.pos = offset;
        Ok(())
    }

    fn skip(&mut self, len: usize) -> AppResult<()> {
        let next = self
            .pos
            .checked_add(len)
            .ok_or_else(|| AppError::BinaryDecode("Integer overflow on skip".into()))?;
        self.seek(next)
    }
}

fn inflate_scenario(b64: &str) -> AppResult<Vec<u8>> {
    let compressed = base64::engine::general_purpose::STANDARD.decode(b64.trim())?;
    let mut out = Vec::with_capacity(compressed.len() * 4);
    if compressed.starts_with(&[0x1f, 0x8b]) {
        let mut decoder = GzDecoder::new(&compressed[..]);
        decoder
            .read_to_end(&mut out)
            .map_err(|e| AppError::BinaryDecode(format!("Gzip inflate failed: {e}")))?;
    } else {
        let mut decoder = ZlibDecoder::new(&compressed[..]);
        decoder
            .read_to_end(&mut out)
            .map_err(|e| AppError::BinaryDecode(format!("Zlib inflate failed: {e}")))?;
    }
    Ok(out)
}

#[derive(Debug)]
struct FrameSample {
    time: f32,
    distances: Vec<f32>,
    hps: Vec<u16>,
    temptations: Vec<i8>,
}

/// Decodes `race_scenario` (Base64 -> Gzip -> Little-Endian) using hakuraku's Tier A layout.
pub fn decode_race_scenario(b64: &str) -> AppResult<ParsedRoundScenario> {
    let raw = inflate_scenario(b64)?;
    let mut cur = BinaryCursor::new(&raw);

    // Header
    let max_length = cur.read_i32_le()?;
    if max_length < 4 {
        return Err(AppError::BinaryDecode("Invalid header max_length".into()));
    }
    let _version = cur.read_i32_le()?;
    cur.seek(4 + max_length as usize)?;

    // RaceStruct (16 bytes)
    let _distance_diff_max = cur.read_f32_le()?;
    let horse_num = cur.read_i32_le()? as usize;
    let horse_frame_size = cur.read_i32_le()? as usize;
    let horse_result_size = cur.read_i32_le()? as usize;
    if horse_num == 0 || horse_num > 32 || horse_frame_size < 12 || horse_result_size < 31 {
        return Err(AppError::BinaryDecode(format!(
            "Unexpected race struct dims: horse_num={horse_num}, frame_sz={horse_frame_size}, result_sz={horse_result_size}"
        )));
    }

    // Padding 1
    let pad1 = cur.read_i32_le()?.max(0) as usize;
    cur.skip(pad1)?;

    // Frames
    let frame_count = cur.read_i32_le()?.max(0) as usize;
    let frame_size = cur.read_i32_le()?.max(0) as usize;
    let mut frames = Vec::with_capacity(frame_count);
    let mut max_distance: f32 = 0.0;

    for _ in 0..frame_count {
        let frame_start = cur.pos;
        let time = cur.read_f32_le()?;
        let mut distances = Vec::with_capacity(horse_num);
        let mut hps = Vec::with_capacity(horse_num);
        let mut temptations = Vec::with_capacity(horse_num);

        for _ in 0..horse_num {
            let hf_start = cur.pos;
            let distance = cur.read_f32_le()?;
            let _lane_position = cur.read_u16_le()?;
            let _speed = cur.read_u16_le()?;
            let hp = cur.read_u16_le()?;
            let temptation_mode = cur.read_i8()?;
            let _block_front = cur.read_i8()?;
            if distance > max_distance && distance < 10000.0 {
                max_distance = distance;
            }
            distances.push(distance);
            hps.push(hp);
            temptations.push(temptation_mode);
            cur.seek(hf_start + horse_frame_size)?;
        }

        frames.push(FrameSample {
            time,
            distances,
            hps,
            temptations,
        });
        cur.seek(frame_start + frame_size)?;
    }

    // Padding 2
    let pad2 = cur.read_i32_le()?.max(0) as usize;
    cur.skip(pad2)?;

    // Horse results
    struct RawResult {
        finish_order: i32,
        finish_time: f32,
        start_delay_time: f32,
        finish_time_raw: f32,
    }
    let mut raw_results = Vec::with_capacity(horse_num);
    for _ in 0..horse_num {
        let hr_start = cur.pos;
        let finish_order = cur.read_i32_le()?;
        let finish_time = cur.read_f32_le()?;
        let _finish_diff_time = cur.read_f32_le()?;
        let start_delay_time = cur.read_f32_le()?;
        let _guts_order = cur.read_u8()?;
        let _wiz_order = cur.read_u8()?;
        let _last_spurt = cur.read_f32_le()?;
        let _running_style = cur.read_u8()?;
        let _defeat = cur.read_i32_le()?;
        let finish_time_raw = cur.read_f32_le()?;
        raw_results.push(RawResult {
            finish_order,
            finish_time,
            start_delay_time,
            finish_time_raw,
        });
        cur.seek(hr_start + horse_result_size)?;
    }

    // Padding 3
    let pad3 = cur.read_i32_le()?.max(0) as usize;
    cur.skip(pad3)?;

    // Events
    let event_count = cur.read_i32_le()?.max(0) as usize;
    let mut skill_events: Vec<(f32, usize, u32)> = Vec::new();
    let mut duel_horses = vec![false; horse_num];

    for _ in 0..event_count {
        let event_size = cur.read_i16_le()?.max(0) as usize;
        let ev_start = cur.pos;
        let frame_time = cur.read_f32_le()?;
        let event_type = cur.read_i8()?;
        let param_count = cur.read_i8()?.max(0) as usize;
        let mut params = Vec::with_capacity(param_count);
        for _ in 0..param_count {
            params.push(cur.read_i32_le()?);
        }
        cur.seek(ev_start + event_size)?;

        // event_type == 3: SKILL(horseIdx, skillId, ...)
        if event_type == 3 && params.len() >= 2 {
            if let (Ok(h_idx), Ok(skill_id)) =
                (usize::try_from(params[0]), u32::try_from(params[1]))
                && h_idx < horse_num
                && skill_id > 0
            {
                skill_events.push((frame_time, h_idx, skill_id));
            }
        } else if event_type == 5
            && !params.is_empty()
            && let Ok(h_idx) = usize::try_from(params[0])
            && h_idx < horse_num
        {
            // event_type == 5: COMPETE_FIGHT (Duel)
            duel_horses[h_idx] = true;
        }
    }

    // Snap course length to nearest 100m when close (tracks are 1000..3600m)
    let rounded_100 = ((max_distance / 100.0).round() * 100.0) as u16;
    let course_length_m = if (max_distance - rounded_100 as f32).abs() <= 45.0 && rounded_100 >= 800
    {
        rounded_100
    } else {
        max_distance.round().max(0.0) as u16
    };
    let course_f32 = (course_length_m.max(1)) as f32;

    // Phase checkpoint orders at 50% (Mid-Race) and 66.7% (Late-Race Entry)
    let mid_orders = rank_at_leader_distance(&frames, horse_num, course_f32 * 0.5);
    let late_orders = rank_at_leader_distance(&frames, horse_num, course_f32 * (2.0 / 3.0));

    let mut horses = Vec::with_capacity(horse_num);
    for (h_idx, rr) in raw_results.iter().enumerate() {
        let effective_finish_time = if rr.finish_time_raw > 0.0 {
            rr.finish_time_raw
        } else {
            rr.finish_time
        };

        // freezeHpAtFinish & rushed_ms
        let mut finish_hp: Option<u16> = None;
        let mut hit_zero_hp = false;
        let mut rushed_sec: f32 = 0.0;
        let mut prev_time: Option<f32> = None;
        let mut prev_rushed = false;

        for fr in &frames {
            if let Some(pt) = prev_time
                && prev_rushed
                && fr.time > pt
            {
                rushed_sec += fr.time - pt;
            }
            prev_time = Some(fr.time);
            prev_rushed = fr.temptations[h_idx] > 0;

            if fr.time <= effective_finish_time {
                let hp = fr.hps[h_idx];
                finish_hp = Some(hp);
                if hp == 0 {
                    hit_zero_hp = true;
                }
            }
        }

        let start_delay_ms = (rr.start_delay_time.max(0.0) * 1000.0).round() as u16;
        let finish_time_ms = (effective_finish_time.max(0.0) * 1000.0).round() as u32;

        horses.push(HorseScenarioStats {
            finish_order: rr.finish_order,
            finish_time_ms,
            mid_race_order: mid_orders.as_ref().map(|o| o[h_idx]),
            late_entry_order: late_orders.as_ref().map(|o| o[h_idx]),
            finish_hp,
            hit_zero_hp,
            start_delay_ms,
            is_late_start: rr.start_delay_time >= 0.08,
            rushed_ms: (rushed_sec * 1000.0).round() as u32,
            had_duel: duel_horses[h_idx],
            skill_procs: HashMap::new(),
        });
    }

    // Classify skill activation phases
    for (frame_time, h_idx, skill_id) in skill_events {
        let dist = interpolate_horse_distance(&frames, h_idx, frame_time);
        let ratio = dist / course_f32;
        let phase: u8 = if ratio < (1.0 / 6.0) {
            0
        } else if ratio < (2.0 / 3.0) {
            1
        } else {
            2
        };

        horses[h_idx]
            .skill_procs
            .entry(skill_id)
            .and_modify(|(_, count)| *count = count.saturating_add(1))
            .or_insert((phase, 1));
    }

    Ok(ParsedRoundScenario {
        course_length_m,
        horses,
    })
}

fn rank_at_leader_distance(
    frames: &[FrameSample],
    horse_num: usize,
    target_dist: f32,
) -> Option<Vec<u8>> {
    let frame = frames
        .iter()
        .find(|f| f.distances.iter().any(|&d| d >= target_dist))?;

    let mut indexed: Vec<(usize, f32)> = frame.distances.iter().copied().enumerate().collect();
    indexed.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut orders = vec![0u8; horse_num];
    for (rank, (h_idx, _)) in indexed.into_iter().enumerate() {
        orders[h_idx] = (rank + 1) as u8;
    }
    Some(orders)
}

fn interpolate_horse_distance(frames: &[FrameSample], h_idx: usize, time: f32) -> f32 {
    if frames.is_empty() {
        return 0.0;
    }
    let idx = frames.partition_point(|f| f.time < time);
    if idx == 0 {
        return frames[0].distances[h_idx];
    }
    if idx >= frames.len() {
        return frames[frames.len() - 1].distances[h_idx];
    }
    let prev = &frames[idx - 1];
    let next = &frames[idx];
    let dt = next.time - prev.time;
    if dt <= 0.0001 {
        return next.distances[h_idx];
    }
    let alpha = ((time - prev.time) / dt).clamp(0.0, 1.0);
    prev.distances[h_idx] + alpha * (next.distances[h_idx] - prev.distances[h_idx])
}
