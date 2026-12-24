// Fills in each ticket's parts list (reserved and installed), with one query for all of them.
use super::reserve::{TicketPart, SELECT_TICKET_PART};
use crate::bikes::ticket::Ticket;
use sqlx::{MySqlPool, QueryBuilder};

pub async fn attach(pool: &MySqlPool, tickets: &mut [Ticket]) -> sqlx::Result<()> {
    if tickets.is_empty() {
        return Ok(());
    }
    let mut query = QueryBuilder::new(format!("{SELECT_TICKET_PART} WHERE r.ticket_id IN ("));
    let mut ids = query.separated(", ");
    for ticket in tickets.iter() {
        ids.push_bind(ticket.id);
    }
    query.push(") ORDER BY r.id");
    let parts: Vec<TicketPart> = query.build_query_as().fetch_all(pool).await?;
    for part in parts {
        if let Some(ticket) = tickets.iter_mut().find(|ticket| ticket.id == part.ticket_id) {
            ticket.parts.push(part);
        }
    }
    Ok(())
}
