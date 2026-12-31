use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::{AppError, AppResult};

use super::CatalogStore;
use super::models::{CatalogEffect, CatalogTrigger, SkillDictionary};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SkillHoverDto {
    pub id: u32,
    pub icon_id: i32,
    pub name: String,
    pub desc: String,
    pub rarity: String,
    pub inherited: bool,
    pub unreleased_en: bool,
    pub activation: String,
    pub cost: Option<u32>,
    pub evolved_from_name: Option<String>,
    pub parent_skill_name: Option<String>,
    pub triggers: Vec<FormattedTriggerDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct FormattedTriggerDto {
    pub index: u8,
    pub duration_sec: Option<f64>,
    pub precondition_raw: Option<String>,
    pub precondition_natural: Vec<Vec<String>>,
    pub condition_raw: String,
    pub condition_natural: Vec<Vec<String>>,
    pub effects: Vec<FormattedEffectDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct FormattedEffectDto {
    pub effect_type: i32,
    pub label: String,
    pub formatted_value: String,
    pub kind: String,
    pub target_label: Option<String>,
    pub value_scale_label: Option<String>,
    pub is_debuff: bool,
}

pub fn format_skill_hover(store: &CatalogStore, skill_id: u32) -> AppResult<SkillHoverDto> {
    let guard = store.read()?;
    let skill = guard
        .catalog
        .skills
        .get(&skill_id.to_string())
        .ok_or_else(|| AppError::Catalog(format!("Skill {skill_id} not found in catalog")))?;

    let evolved_from_name = skill
        .evolved_from
        .and_then(|id| guard.catalog.skills.get(&id.to_string()))
        .map(|s| s.name.clone());
    let parent_skill_name = skill
        .parent_skill_id
        .and_then(|id| guard.catalog.skills.get(&id.to_string()))
        .map(|s| s.name.clone());

    let triggers = skill
        .triggers
        .iter()
        .enumerate()
        .map(|(i, t)| format_trigger((i + 1) as u8, t, &guard.dictionary))
        .collect();

    Ok(SkillHoverDto {
        id: skill_id,
        icon_id: skill.icon_id,
        name: skill.name.clone(),
        desc: skill.desc.clone(),
        rarity: skill.rarity.clone(),
        inherited: skill.inherited,
        unreleased_en: skill.unreleased_en,
        activation: skill.activation.clone(),
        cost: skill.cost,
        evolved_from_name,
        parent_skill_name,
        triggers,
    })
}

fn format_trigger(index: u8, t: &CatalogTrigger, dict: &SkillDictionary) -> FormattedTriggerDto {
    let precondition_natural = t
        .precondition
        .as_deref()
        .map(|s| translate_condition_dsl(s, dict))
        .unwrap_or_default();
    let condition_natural = translate_condition_dsl(&t.condition, dict);
    let effects = t.effects.iter().map(|e| format_effect(e, dict)).collect();

    FormattedTriggerDto {
        index,
        duration_sec: if t.base_time < 0 {
            None
        } else {
            Some((t.base_time as f64) / 10000.0)
        },
        precondition_raw: t.precondition.clone(),
        precondition_natural,
        condition_raw: t.condition.clone(),
        condition_natural,
        effects,
    }
}

fn format_effect(e: &CatalogEffect, dict: &SkillDictionary) -> FormattedEffectDto {
    let type_key = e.effect_type.to_string();
    let def = dict.effect_types.get(&type_key);
    let label = def
        .map(|d| d.label.clone())
        .unwrap_or_else(|| format!("Effect #{}", e.effect_type));
    let kind = def
        .map(|d| d.kind.clone())
        .unwrap_or_else(|| "special".to_string());
    let unit = def.map(|d| d.unit.as_str()).unwrap_or("raw");
    let scale = def.map(|d| d.scale).unwrap_or(1.0);

    let formatted_value = if e.value_scale.is_some() && e.value == 0 {
        "Special scaling".to_string()
    } else {
        let scaled = (e.value as f64) / if scale == 0.0 { 1.0 } else { scale };
        let sign = if scaled > 0.0 { "+" } else { "" };
        match unit {
            "m_per_s" => format!("{sign}{scaled:.2} m/s"),
            "m_per_s2" => format!("{sign}{scaled:.2} m/s²"),
            "percent_hp" | "percent" => format!("{sign}{scaled:.1}%"),
            "s" => format!("{sign}{scaled:.1}s"),
            "m" => format!("{sign}{scaled:.1} m"),
            "stat" => format!("{sign}{}", e.value / 10000),
            "multiplier" => format!("{scaled:.2}x"),
            "flag" => "Active".to_string(),
            _ => format!("{sign}{}", e.value),
        }
    };

    let target_label = e
        .target
        .and_then(|t| dict.target_types.get(&t.to_string()).cloned())
        .filter(|lbl| lbl != "Self");

    let value_scale_label = e
        .value_scale
        .and_then(|vs| dict.value_scales.get(&vs.to_string()).cloned());

    let is_debuff = e.value < 0 || kind == "debuff";

    FormattedEffectDto {
        effect_type: e.effect_type,
        label,
        formatted_value,
        kind,
        target_label,
        value_scale_label,
        is_debuff,
    }
}

#[derive(Debug, Clone)]
struct Atom<'a> {
    var: &'a str,
    op: &'a str,
    val: &'a str,
}

fn parse_atom(raw: &str) -> Option<Atom<'_>> {
    for op in ["==", "!=", ">=", "<=", ">", "<"] {
        if let Some((var, val)) = raw.split_once(op) {
            return Some(Atom {
                var: var.trim(),
                op,
                val: val.trim(),
            });
        }
    }
    None
}

fn rate_to_tt12_rank_min(rate: i64) -> i64 {
    ((rate as f64 * 12.0) / 100.0).ceil().clamp(1.0, 12.0) as i64
}

fn rate_to_tt12_rank_max(rate: i64) -> i64 {
    ((rate as f64 * 12.0) / 100.0).floor().clamp(1.0, 12.0) as i64
}

fn ordinal(n: i64) -> String {
    let suffix = match n % 100 {
        11..=13 => "th",
        _ => match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    format!("{n}{suffix}")
}

/// Translates `condition` / `precondition` DSL into OR-branches of human-readable AND clauses.
pub fn translate_condition_dsl(raw: &str, dict: &SkillDictionary) -> Vec<Vec<String>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return vec![];
    }

    trimmed
        .split('@')
        .map(|branch| translate_and_branch(branch.trim(), dict))
        .filter(|b| !b.is_empty())
        .collect()
}

fn translate_and_branch(branch: &str, dict: &SkillDictionary) -> Vec<String> {
    let atoms: Vec<Option<Atom<'_>>> = branch
        .split('&')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(parse_atom)
        .collect();
    let raw_parts: Vec<&str> = branch
        .split('&')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    let mut out = Vec::new();
    let mut consumed = vec![false; atoms.len()];

    // Merge paired range bounds like order_rate>=50 & order_rate<=70 -> Pos 6th-8th (of 12)
    for (var, fmt_kind) in [
        ("order_rate", "tt12"),
        ("order", "rank"),
        ("distance_rate", "pct"),
    ] {
        let mut lo_idx = None;
        let mut hi_idx = None;
        for (i, atom_opt) in atoms.iter().enumerate() {
            if consumed[i] {
                continue;
            }
            if let Some(a) = atom_opt {
                if a.var == var && (a.op == ">=" || a.op == ">") {
                    lo_idx = Some(i);
                } else if a.var == var && (a.op == "<=" || a.op == "<") {
                    hi_idx = Some(i);
                }
            }
        }
        if let (Some(li), Some(hi)) = (lo_idx, hi_idx)
            && let (Some(la), Some(ha)) = (&atoms[li], &atoms[hi])
            && let (Ok(lv), Ok(hv)) = (la.val.parse::<i64>(), ha.val.parse::<i64>())
        {
            consumed[li] = true;
            consumed[hi] = true;
            let text = match fmt_kind {
                "tt12" => {
                    let r_lo = rate_to_tt12_rank_min(lv);
                    let r_hi = rate_to_tt12_rank_max(hv);
                    format!("Pos {}–{} (of 12)", ordinal(r_lo), ordinal(r_hi))
                }
                "rank" => format!("Pos {}–{}", ordinal(lv), ordinal(hv)),
                _ => format!("Course Progress {lv}%–{hv}%"),
            };
            out.push(text);
        }
    }

    for (i, atom_opt) in atoms.iter().enumerate() {
        if consumed[i] {
            continue;
        }
        match atom_opt {
            Some(a) => out.push(translate_single_atom(a, dict)),
            None => out.push(raw_parts[i].to_string()),
        }
    }

    out
}

fn translate_single_atom(a: &Atom<'_>, dict: &SkillDictionary) -> String {
    let Some(def) = dict.condition_vars.get(a.var) else {
        return format!("{}{}{}", a.var, a.op, a.val);
    };

    if a.op == "!="
        && a.val == "0"
        && let Some(neq) = &def.neq_zero
    {
        return neq.clone();
    }

    match def.kind.as_str() {
        "bool" => {
            if a.val == "1" && a.op == "==" {
                def.label.clone()
            } else if a.val == "0" && a.op == "==" {
                format!("Not {}", def.label)
            } else {
                format!("{} {} {}", def.label, a.op, a.val)
            }
        }
        "enum" => {
            if let Some(values) = &def.values
                && let Some(mapped) = values.get(a.val)
            {
                return match a.op {
                    "==" => mapped.clone(),
                    "!=" => format!("Not {mapped}"),
                    ">=" => format!("{mapped} or later"),
                    "<=" => format!("{mapped} or earlier"),
                    _ => format!("{} {} {}", def.label, a.op, mapped),
                };
            }
            format!("{} {} {}", def.label, a.op, a.val)
        }
        "tt12_order_rate" => {
            if let Ok(rate) = a.val.parse::<i64>() {
                match a.op {
                    ">=" => format!(
                        "Pos {} or worse (of 12)",
                        ordinal(rate_to_tt12_rank_min(rate))
                    ),
                    "<=" => format!("Pos 1st–{} (of 12)", ordinal(rate_to_tt12_rank_max(rate))),
                    "==" => format!("Pos {} (of 12)", ordinal(rate_to_tt12_rank_min(rate))),
                    _ => format!("{} {} {}%", def.label, a.op, rate),
                }
            } else {
                format!("{} {} {}", def.label, a.op, a.val)
            }
        }
        "seconds" => format!("{} {} {}s", def.label, a.op, a.val),
        "percent" => format!("{} {} {}%", def.label, a.op, a.val),
        "decimeters" => {
            if let Ok(dm) = a.val.parse::<f64>() {
                format!("{} {} {:.1}m", def.label, a.op, dm / 10.0)
            } else {
                format!("{} {} {}", def.label, a.op, a.val)
            }
        }
        _ => format!("{} {} {}", def.label, a.op, a.val),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_six_canonical_skills_and_unknown_fallback() {
        let store = CatalogStore::from_baseline().expect("load baseline");

        // 1. It's Going to Be Me (110031) & inherited (910031)
        let cv = format_skill_hover(&store, 110031).expect("110031");
        assert_eq!(cv.name, "It's Going to Be Me");
        assert_eq!(cv.rarity, "unique");
        assert_eq!(cv.activation, "guaranteed");
        assert_eq!(cv.triggers.len(), 1);
        assert_eq!(cv.triggers[0].duration_sec, Some(5.0));
        assert_eq!(cv.triggers[0].effects[0].formatted_value, "+0.45 m/s");

        let cv_inh = format_skill_hover(&store, 910031).expect("910031");
        assert_eq!(cv_inh.name, "It's Going to Be Me");
        assert!(cv_inh.inherited);
        assert_eq!(
            cv_inh.parent_skill_name.as_deref(),
            Some("It's Going to Be Me")
        );

        // 2. Beyond the Other Side (100591) with @ OR-branch and order_rate 50..70
        let mp = format_skill_hover(&store, 100591).expect("100591");
        assert_eq!(mp.name, "Beyond the Other Side");
        assert_eq!(mp.triggers[0].condition_natural.len(), 2);
        assert!(
            mp.triggers[0].condition_natural[0]
                .iter()
                .any(|c| c == "Pos 6th–8th (of 12)")
        );

        // 3. Christmas Eve Miracle Run! (110061) with 3 effects
        let fm = format_skill_hover(&store, 110061).expect("110061");
        assert_eq!(fm.triggers[0].effects.len(), 3);
        assert_eq!(fm.triggers[0].effects[2].formatted_value, "+3.5%");

        // 4. Blasting Off! (100401111) evolved from Gear Change (201051)
        let evo = format_skill_hover(&store, 100401111).expect("100401111");
        assert_eq!(evo.rarity, "evolved");
        assert_eq!(evo.evolved_from_name.as_deref(), Some("Gear Change"));

        // 5. Keen Insight (200691) debuff
        let ke = format_skill_hover(&store, 200691).expect("200691");
        assert!(ke.triggers[0].effects[1].is_debuff);
        assert_eq!(
            ke.triggers[0].effects[1].target_label.as_deref(),
            Some("All Enemies Ahead")
        );

        // 6. Crown of Drifting Snow (100751) JP 3-trigger + value_scale
        let cds = format_skill_hover(&store, 100751).expect("100751");
        assert!(cds.unreleased_en);
        assert_eq!(cds.triggers.len(), 3);
        assert_eq!(
            cds.triggers[0].effects[0].value_scale_label.as_deref(),
            Some("Special Scaling (Mile/Medium)")
        );

        // 7. Unknown variable fallback
        let dict = &store.read().unwrap().dictionary;
        let parsed = translate_condition_dsl("future_jp_var==42&phase==1", dict);
        assert_eq!(
            parsed,
            vec![vec![
                "future_jp_var==42".to_string(),
                "Mid-Race".to_string()
            ]]
        );
    }
}
