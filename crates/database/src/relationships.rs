use af_archive::ArchiveFlowId;
use af_core::Relationship;
use rusqlite::{params, Connection};

use crate::{row, DatabaseError};

/// Links between entities of any kind.
pub struct RelationshipRepository<'c>(pub(crate) &'c Connection);

impl RelationshipRepository<'_> {
    pub fn insert(&self, relationship: &Relationship) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO relationships (id, kind, from_id, to_id, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                relationship.id.as_str(),
                row::to_name(&relationship.kind)?,
                relationship.from_id.as_str(),
                relationship.to_id.as_str(),
                relationship.created_at.as_microsecond(),
            ],
        )?;
        Ok(())
    }

    /// All links from or to `entity`, ordered by id.
    pub fn of(&self, entity: &ArchiveFlowId) -> Result<Vec<Relationship>, DatabaseError> {
        let relationships = self
            .0
            .prepare_cached(
                "SELECT * FROM relationships WHERE from_id = ?1 OR to_id = ?1 ORDER BY id",
            )?
            .query_map([entity.as_str()], |r| {
                Ok(Relationship {
                    id: row::id(r, "id")?,
                    kind: row::name(r, "kind")?,
                    from_id: row::text(r, "from_id", ArchiveFlowId::try_from)?,
                    to_id: row::text(r, "to_id", ArchiveFlowId::try_from)?,
                    created_at: row::time(r, "created_at")?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(relationships)
    }
}
