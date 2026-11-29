import { useState } from 'react';
import { archivedLists, setSettings, shoppingLists, useData } from '../lib/store';
import { Banner, Icon, IconButton, useBack } from './components';
import { NewList } from './Lists';
import { NotesBoard, SortSheet } from './Notes';
import { openArchive, searchEverything } from './nav';

/**
 * The Shopping tab: your shopping lists as notes (or Planner cards), the same as Lists, even
 * when there's only one. Shopping lists only show here, never twice.
 */
export function ShoppingScreen() {
  const d = useData();
  const lists = shoppingLists(d);
  const [adding, setAdding] = useState(false);
  const [sorting, setSorting] = useState(false);
  const [arranging, setArranging] = useState(false);
  useBack(arranging ? () => setArranging(false) : undefined);
  return (
    <div className="page">
      <Banner
        title={arranging ? 'Arrange notes' : 'Shopping'}
        actions={
          arranging ? undefined : (
            <>
              <IconButton name="search" label="Search every list" onClick={searchEverything} />
              <IconButton name="sort" label="Sort and view" onClick={() => setSorting(true)} />
            </>
          )
        }
      />
      <main className="scroll">
        <div className="body">
          {lists.length ? (
            <NotesBoard lists={lists} arranging={arranging} setArranging={setArranging} />
          ) : (
            <>
              <div className="empty">
                <Icon name="cart" size={44} />
                <span>No shopping list yet. Make one here, or turn any list into a shopping list from its options.</span>
              </div>
              <button className="btn white" onClick={() => setSettings({ shoppingTab: false })}>
                Hide the Shopping tab
              </button>
            </>
          )}
          {!arranging && (
            <button className="add-dashed" onClick={() => setAdding(true)}>
              <Icon name="plus" size={18} /> New shopping list
            </button>
          )}
        </div>
      </main>
      {adding && <NewList kind="shopping" onClose={() => setAdding(false)} />}
      {sorting && <SortSheet onClose={() => setSorting(false)} onArrange={() => setArranging(true)} archived={archivedLists(d).length} onArchive={openArchive} />}
    </div>
  );
}
