use crate::contract::{Area, Profile};

struct Discipline {
    code: &'static str,
    name: &'static str,
    budget: &'static str,
    members: [&'static str; 3],
    flagship_role: &'static str,
}

const DISCIPLINES: [Discipline; 4] = [
    Discipline {
        code: "6.4", name: "Reflectical · Chaotic System", budget: "4M",
        members: ["Robust", "Zenith", "Savant"],
        flagship_role: "Dynamic Orchestrator",
    },
    Discipline {
        code: "6.3", name: "Synthetical · Complex System", budget: "3M",
        members: ["Vertex", "Zenith", "Savant"],
        flagship_role: "Flagship / Synthesis Coordinator",
    },
    Discipline {
        code: "6.2", name: "Dialectical · Complicated System", budget: "2M",
        members: ["Zenith", "Robust", "Vertex"],
        flagship_role: "Flagship / Decision Architect",
    },
    Discipline {
        code: "6.1", name: "Analytical · Clear System", budget: "1M",
        members: ["Savant", "Robust", "Vertex"],
        flagship_role: "Flagship / Research Lead",
    },
];

const CHARACTERS: [(&str, &str); 3] = [
    ("Stark", "Strategic"),
    ("Grand", "Systematic"),
    ("Flash", "Fast"),
];

pub fn profiles(area: Area) -> Vec<Profile> {
    let mut result = Vec::with_capacity(12);
    for discipline in &DISCIPLINES {
        let group = format!("{} {}", discipline.code, discipline.name);
        for index in 0..3 {
            let (member, subtitle, is_admiral) = match area {
                Area::Chat => (CHARACTERS[index].0, CHARACTERS[index].1, false),
                Area::Work => {
                    let role = if index == 0 || discipline.code == "6.4" {
                        discipline.flagship_role
                    } else {
                        "Supporting Specialist"
                    };
                    (discipline.members[index], role, index == 0)
                }
            };
            result.push(Profile {
                id: format!("SUB-Q{}-{}", discipline.code, member),
                area, discipline: discipline.code, group_title: group.clone(),
                budget: discipline.budget, subtitle, is_admiral,
            });
        }
    }
    result
}
