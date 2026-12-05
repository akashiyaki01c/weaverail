import {
  Menu,
  Submenu,
  MenuItem,
  PredefinedMenuItem,
  type MenuItemOptions,
} from '@tauri-apps/api/menu';
import { invoke } from '@tauri-apps/api/core';

// Keep a reference to the menu so it is not garbage collected while in use.
let appMenu: Menu | null = null;

/**
 * Creates and sets up the native application menu with file operations.
 * This should be called once during app startup.
 */
export async function setupNativeMenu() {
  // --- File menu items ---
  // Custom items use MenuItem.new() with an `action` handler that invokes
  // the corresponding Rust IPC commands.
  const newProjectItem = await MenuItem.new({
    id: 'new-project',
    text: 'New Project',
    accelerator: 'CmdOrCtrl+N',
    action: async () => {
      await invoke('new_project');
    },
  } as MenuItemOptions);

  const openProjectItem = await MenuItem.new({
    id: 'open-project',
    text: 'Open Project...',
    accelerator: 'CmdOrCtrl+O',
    action: async () => {
      await invoke('open_project_dialog');
    },
  } as MenuItemOptions);

  const openSampleItem = await MenuItem.new({
    id: 'open-sample',
    text: 'Open Sample Project',
    action: async () => {
      await invoke('open_sample_project');
    },
  } as MenuItemOptions);

  const openFolderItem = await MenuItem.new({
    id: 'open-folder',
    text: 'Open Project Folder...',
    action: async () => {
      await invoke('open_project_folder_dialog');
    },
  } as MenuItemOptions);

  const saveProjectItem = await MenuItem.new({
    id: 'save-project',
    text: 'Save Project',
    accelerator: 'CmdOrCtrl+S',
    action: async () => {
      await invoke('save_project');
    },
  } as MenuItemOptions);

  const saveAsItem = await MenuItem.new({
    id: 'save-as',
    text: 'Save As Project...',
    accelerator: 'CmdOrCtrl+Shift+S',
    action: async () => {
      await invoke('save_project_as_dialog');
    },
  } as MenuItemOptions);

  const validateProjectItem = await MenuItem.new({
    id: 'validate-project',
    text: 'Validate Project',
    action: async () => {
      await invoke('validate_project');
    },
  } as MenuItemOptions);

  // Predefined quit item (native behavior)
  const quitItem = await PredefinedMenuItem.new({ item: 'Quit', text: 'Quit Weaverail' });

  // --- File submenu ---
  const fileSubmenu = await Submenu.new({
    text: 'File',
    items: [
      newProjectItem,
      openProjectItem,
      openSampleItem,
      openFolderItem,
      await PredefinedMenuItem.new({ item: 'Separator' }),
      saveProjectItem,
      saveAsItem,
      await PredefinedMenuItem.new({ item: 'Separator' }),
      validateProjectItem,
      await PredefinedMenuItem.new({ item: 'Separator' }),
      quitItem,
    ],
  });

  // --- Edit submenu ---
  const editSubmenu = await Submenu.new({
    text: 'Edit',
    items: [
      await PredefinedMenuItem.new({ item: 'Undo' }),
      await PredefinedMenuItem.new({ item: 'Redo' }),
      await PredefinedMenuItem.new({ item: 'Separator' }),
      await PredefinedMenuItem.new({ item: 'Cut' }),
      await PredefinedMenuItem.new({ item: 'Copy' }),
      await PredefinedMenuItem.new({ item: 'Paste' }),
      await PredefinedMenuItem.new({ item: 'PasteAndMatchStyle' }),
      await PredefinedMenuItem.new({ item: 'SelectAll' }),
    ],
  });

  // --- Window submenu ---
  const windowSubmenu = await Submenu.new({
    text: 'Window',
    items: [
      await PredefinedMenuItem.new({ item: 'Minimize' }),
      await PredefinedMenuItem.new({ item: 'Maximize' }),
      await PredefinedMenuItem.new({ item: 'CloseWindow' }),
    ],
  });

  // --- Help submenu ---
  const helpSubmenu = await Submenu.new({
    text: 'Help',
    items: [
      await PredefinedMenuItem.new({ item: { About: null } }),
      await PredefinedMenuItem.new({ item: 'Services' }),
      await PredefinedMenuItem.new({ item: 'Separator' }),
      await PredefinedMenuItem.new({ item: 'Hide' }),
      await PredefinedMenuItem.new({ item: 'HideOthers' }),
      await PredefinedMenuItem.new({ item: 'ShowAll' }),
      await PredefinedMenuItem.new({ item: 'Separator' }),
      await PredefinedMenuItem.new({ item: 'StartDictation' }),
      await PredefinedMenuItem.new({ item: 'EmojiAndSymbols' }),
    ],
  });

  // Create the top-level menu with all submenus
  appMenu = await Menu.new({
    items: [fileSubmenu, editSubmenu, windowSubmenu, helpSubmenu],
  });

  // Set as the application menu (macOS) or window menu (Windows/Linux)
  await appMenu.setAsAppMenu();
}