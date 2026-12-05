use serde::{de::Error, Deserialize, Deserializer, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunLimits {
    #[serde(
        default,
        deserialize_with = "optional_limit",
        skip_serializing_if = "Option::is_none"
    )]
    pub actions: Option<u32>,
    #[serde(
        default,
        deserialize_with = "optional_limit",
        skip_serializing_if = "Option::is_none"
    )]
    pub minutes: Option<u32>,
}

fn optional_limit<'de, D: Deserializer<'de>>(reader: D) -> Result<Option<u32>, D::Error> {
    Option::<u32>::deserialize(reader)
        .map_err(|_| D::Error::custom("上限请填写 1 至 4294967295 的整数，留空表示不限。"))
}

impl RunLimits {
    pub fn is_empty(&self) -> bool {
        self.actions.is_none() && self.minutes.is_none()
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.actions == Some(0) || self.minutes == Some(0) {
            return Err("上限请填写大于零的整数，留空表示不限。".into());
        }
        Ok(())
    }

    pub(crate) fn reached(self, actions: u64, wall_ms: u64) -> Option<LimitReached> {
        if let Some(limit) = self.actions.filter(|n| actions >= u64::from(*n)) {
            return Some(LimitReached {
                kind: LimitKind::Actions,
                limit,
            });
        }
        self.minutes
            .filter(|n| wall_ms >= u64::from(*n) * 60_000)
            .map(|limit| LimitReached {
                kind: LimitKind::Minutes,
                limit,
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitKind {
    Actions,
    Minutes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LimitReached {
    pub kind: LimitKind,
    pub limit: u32,
}

impl LimitReached {
    pub fn reason(&self) -> String {
        let unit = match self.kind {
            LimitKind::Actions => "个动作",
            LimitKind::Minutes => "分钟",
        };
        format!("用到了你设的上限：{} {unit}", self.limit)
    }
}
