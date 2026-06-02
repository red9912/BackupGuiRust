import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import 'bootstrap/dist/css/bootstrap.min.css';
import "bootstrap-icons/font/bootstrap-icons.css";
import HomePage from './pages/HomePage';
import { ToastContainer, toast } from 'react-toastify';
import 'react-toastify/dist/ReactToastify.css';
import "./App.css";

function App() {

  const [preferences, setPreferences] = useState({});
  const [preferences_btns, setPreferencesBtns] = useState({});
  const [selectedPreferences, setSelectedPreferences] = useState(null);
  const [language, setLanguage] = useState("EN");
  const [destination, setDestination] = useState(null);
  const [isFirstUpdate, setIsFirstUpdate] = useState(true);

  // Disabilita tasto destro
  useEffect(() => {
    // Listener per l'evento "contextmenu" sull'intera finestra
    const handleContextMenu = (event) => {
      event.preventDefault();
    };

    window.addEventListener('contextmenu', handleContextMenu);

    return () => {
      window.removeEventListener('contextmenu', handleContextMenu);
    };
  }, []);

  useEffect(() => {
    fetchPreferences();
    fetchLanguage();
    fetchDestination();
    reSetPreferencesBtns();
  }, []);

  useEffect(() => {
    // Esegui reSetPreferencesBtns solo al primo aggiornamento di preferences
    if (isFirstUpdate) {
      reSetPreferencesBtns(); // Imposta a false dopo la prima esecuzione
    }
  }, [preferences]);

  const updateLanguage = async (newLanguage) => {
    try {
      await invoke("set_language", { newLanguage });
      setLanguage(newLanguage);
    } catch (error) {
      console.error("Error setting language:", error);
    }
  };

  const saveSettings = async () => {
    try {
      await invoke("save_settings");
    } catch (error) {
      console.error("Error saving settings:", error);
    }
  };

  const fetchLanguage = async () => {
    try {
      const lang = await invoke("get_language");
      setLanguage(lang);
    } catch (error) {
      console.error("Error fetching language:", error);
    }
  };

  const fetchDestination = async () => {
    try {
      const dest = await invoke("get_destination");
      setDestination(dest);
    } catch (error) {
      console.error("Error fetching destination:", error);
    }
  };  

  const fetchPreferences = async () => {
    try {
      let pref_keys = Object.keys(preferences)
      const prefs = await invoke("get_preferences");
      console.log("Settings:",prefs)
      // Assicurati che prefs contenga almeno un elemento
      const keys = Object.keys(prefs);
      let lastKey = keys.filter(x => !pref_keys.includes(x))[0];
      if (!lastKey)
        lastKey = keys[keys.length - 1]; // Ottieni l'ultima chiave
      console.log(keys)
      if (lastKey) {
        // Crea un oggetto che include il path e l'ultimo elemento
        const lastElementWithPath = {
          path: lastKey,
          ...prefs[lastKey],
        };
  
        // Imposta lo stato selectedPreferences con l'ultimo elemento che include il path
        setSelectedPreferences(lastElementWithPath);
      }else{
        setSelectedPreferences(null);
      }

      
      setPreferences(prefs);
    } catch (error) {
      console.error("Error fetching preferences:", error);
    }
  };

  const reSetPreferencesBtns = async () => {
    setPreferencesBtns({});
    console.log("Pref start: ", preferences)
    if (preferences && Object.keys(preferences).length > 0){
      for (let key_path in preferences) {
        let stuff = [
          preferences[key_path]["desired_ext"],
          preferences[key_path]["unwanted_ext"],
          preferences[key_path]["unwanted_paths"],
        ]
        console.log("Stuff start: ", stuff);
        updatePreferencesBtns(key_path, stuff);
      }
      setIsFirstUpdate(false);
    }
    console.log("Starting: ", preferences_btns);
  };

  const updatePreferencesBtns = (path, stuff) => {
    setPreferencesBtns((prev_preferences_btns) => ({
      ...prev_preferences_btns,
      [path]: stuff,
    }));
    console.log("Stuff: ", stuff);
    console.log(preferences_btns);
  };

  const getPreferencesBtns = () => {
    return preferences_btns;
  };

  const handleAddPath = async (path) => {
    try {
      await invoke("add_path", { path });
      await fetchPreferences();
      if (!preferences_btns[path]){
        updatePreferencesBtns(path,["", "", ""]);
      }
      console.log(preferences, preferences_btns);
    } catch (error) {
      console.error("Error adding path:", error);
    }
  };

  const handleAddDestination = async (path) => {
    try {
      await invoke("set_destination", { destination: path }); // Correggi la chiave dell'oggetto
      setDestination(path); // Aggiorna lo stato della destinazione
      fetchPreferences(); // Facoltativo, ma dipende dal contesto: può non essere necessario aggiornare le preferenze qui
    } catch (error) {
      console.error("Error setting destination:", error); // Correggi il messaggio di errore per chiarezza
    }
  };
  

  const handleAddDirectoryPath = async (dirPath) => {
    try {
      await invoke("add_directory_path", { dirPath });
      await fetchPreferences();
      if (!preferences_btns[dirPath]){
        updatePreferencesBtns(dirPath,["", "", ""]);
      }
      console.log(JSON.stringify(preferences), JSON.stringify(preferences_btns));
    } catch (error) {
      console.error("Error adding directory path:", error);
    }
  };

  const handleRemovePath = async (path) => {
    try {
      await invoke("remove_path", { path });
      fetchPreferences();
      if (preferences_btns[path]){
        delete preferences_btns[path];
      }
    } catch (error) {
      console.error("Error removing path:", error);
    }
  };

  const handleRemoveDestination = async () => {
    console.log("handleRemoveDestination called");
    try {
        await invoke("remove_destination"); // Chiama l'API o la funzione per rimuovere la destinazione
        console.log("Destination removed from backend");
        setDestination(null);
        fetchPreferences(); // Aggiorna lo stato delle preferenze
    } catch (error) {
        console.error("Error removing destination:", error);
    }
};  

  const handleReset = async () => {
    try {
      await invoke('reset_preferences');
      setPreferences({});
      setSelectedPreferences(null); 
      setDestination(null);
      reSetPreferencesBtns();
    } catch (error) {
      console.error("Error resetting preferences:", error);
    }
  };

  const handleSelectPreference = (path) => {
    if (preferences[path]) {
      setSelectedPreferences({ path, ...preferences[path] });
    }
  };

  const updatePreferencesForPath = (path, updatedPrefs) => {
    setPreferences((prevPreferences) => ({
      ...prevPreferences,
      [path]: { ...prevPreferences[path], ...updatedPrefs }
    }));
    console.log('Updating preferences for path:', path, 'with:', updatedPrefs);
    console.log(preferences_btns);

    invoke('set_preferences', {
      path,
      all: updatedPrefs.all || false,
      documents: updatedPrefs.documents || false,
      code: updatedPrefs.code || false,
      archive: updatedPrefs.archive || false,
      image: updatedPrefs.image || false,
      audio: updatedPrefs.audio || false,
      video: updatedPrefs.video || false,
      other: updatedPrefs.other || false,
      unwantedExt: updatedPrefs.unwanted_ext || '',
      desiredExt: updatedPrefs.desired_ext || '',
      unwantedPaths: updatedPrefs.unwanted_paths || '',
    }).catch((error) => {
      console.error('Error updating preferences:', error);
    });
  };

  return (
    <div className="center-container">
      <HomePage
        destination={destination}
        showToast={toast}
        saveSettings={saveSettings}
        updateLanguage={updateLanguage}
        language={language}
        setLanguage={setLanguage}
        preferences={preferences}
        selectedPreferences={selectedPreferences}
        setSelectedPreferences={setSelectedPreferences}
        handleAddPath={handleAddPath}
        handleRemovePath={handleRemovePath}
        handleAddDirectoryPath={handleAddDirectoryPath}
        handleReset={handleReset}
        handleSelectPreference={handleSelectPreference}
        setPreferences={setPreferences}
        updatePreferencesForPath={updatePreferencesForPath}
        handleAddDestination={handleAddDestination}
        handleRemoveDestination={handleRemoveDestination}
        preferences_btns={getPreferencesBtns}
        updatePreferencesBtns={updatePreferencesBtns}
      />
      <ToastContainer />
    </div>
  );
}

export default App;
